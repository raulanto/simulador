//! Lo que hace cada clase de nodo con la entidad que entra: acciones, esperas, decisiones por
//! probabilidad, atributos, registros, llamadas a otra secuencia y el recurso de un Process
//! (cola, enciende su equipo mientras atiende). Lo que toca el almacén está en
//! `sequence_material.rs`.

use super::Plant;
use super::sequence_step::Entry;
use crate::equipment::EquipmentState;
use crate::event::Severity;
use crate::sequence::{RunStatus, Sequence, Step, StepKind};

impl Plant {
    pub(super) fn enter(&mut self, seq: &Sequence, i: usize, step: &Step) -> Entry {
        let p = &step.params;
        // Cualquier nodo puede accionar equipos al entrar (un retardo que apaga la bomba).
        if !step.kind.acts()
            && let Err(e) = self.apply_actions(step)
        {
            return Entry::Fail(e);
        }
        if let (Some(d), Some(r)) = (p.duration, self.run.as_mut())
            && matches!(step.kind, StepKind::Delay)
        {
            r.entity.delay_s = d.sample(&mut r.rng);
        }
        match step.kind {
            StepKind::Process | StepKind::Preparation => match self.apply_actions(step) {
                Ok(()) => Entry::Stay,
                Err(e) => Entry::Fail(e),
            },
            StepKind::Authorization => Entry::Wait(
                RunStatus::WaitingAuthorization,
                format!("«{}» espera la autorización de un supervisor", step.label),
            ),
            StepKind::ManualInput => {
                let fields = if p.fields.is_empty() {
                    "datos".into()
                } else {
                    p.fields.join(", ")
                };
                Entry::Wait(
                    RunStatus::WaitingOperator,
                    format!("«{}»: captura {fields} y continúa", step.label),
                )
            }
            StepKind::Document => {
                let note = if step.note.is_empty() {
                    String::new()
                } else {
                    format!(": {}", step.note)
                };
                self.note(i, format!("Registro «{}»{note}", step.label));
                Entry::Next
            }
            StepKind::OffPage => {
                self.note(i, format!("Sigue en «{}»", step.label));
                Entry::Next
            }
            StepKind::Connector => Entry::Next,
            StepKind::Predefined => self.call(seq, i, step),
            StepKind::Storage => self.store(i, step),
            StepKind::Create => self.create(i, step),
            StepKind::Decide => match p.chance {
                Some(chance) => {
                    let roll = self.run.as_mut().map_or(1.0, |r| r.rng.unit());
                    if roll < chance {
                        Entry::Next
                    } else {
                        Entry::Branch(
                            seq.fail_index(i),
                            format!("{:.0} % de «Sí» no salió", chance * 100.0),
                        )
                    }
                }
                None => Entry::Stay,
            },
            StepKind::Assign => {
                if let Some(r) = &mut self.run {
                    for a in &p.assign {
                        r.entity.attrs.retain(|(k, _)| k != &a.key);
                        r.entity.attrs.push((a.key.clone(), a.value.clone()));
                    }
                }
                Entry::Next
            }
            StepKind::Record => {
                let n = self.run.as_mut().map_or(0.0, |r| {
                    let s = r.stat(i);
                    s.record += 1.0;
                    s.record
                });
                self.note(i, format!("«{}»: {n:.0}", step.label));
                Entry::Next
            }
            StepKind::Separate => {
                if let Some(r) = &mut self.run {
                    let (to, entity) = (seq.next_index(i).unwrap_or(usize::MAX), r.entity.clone());
                    for _ in 1..p.count.max(1) {
                        r.spawn(to, entity.clone());
                    }
                }
                Entry::Next
            }
            StepKind::Dispose => self.dispose(step),
            StepKind::Module => self.join_queue(seq, i, step),
            StepKind::Transport => self.start_trip(seq, i, step),
            StepKind::Decision | StepKind::Data | StepKind::Delay | StepKind::Batch => Entry::Stay,
        }
    }

    /// Llega a la fila de un Process: sortea su paciencia, y si la fila está llena no se forma.
    fn join_queue(&mut self, seq: &Sequence, i: usize, step: &Step) -> Entry {
        let p = &step.params;
        let Some(r) = &mut self.run else {
            return Entry::Stay;
        };
        r.entity.patience_s = p.patience.map_or(0.0, |d| d.sample(&mut r.rng).max(0.0));
        // Lleno: adentro ya están las K = capacidad + fila que caben (ella misma no cuenta).
        let ahead = r.inside(i).saturating_sub(1);
        if let Some(limit) = p.queue_limit
            && ahead >= p.capacity.max(1) + limit
        {
            r.drop_out(seq.fail_index(i), false);
            return Entry::Moved;
        }
        Entry::Stay
    }

    /// ¿Se cansó de esperar en la fila? Entonces sale sin ser atendida.
    pub(super) fn renege(&mut self, seq: &Sequence, i: usize) -> bool {
        let Some(r) = &mut self.run else { return false };
        let e = &r.entity;
        if e.seized || e.patience_s <= 0.0 || e.queue_here_s < e.patience_s {
            return false;
        }
        r.drop_out(seq.fail_index(i), true);
        true
    }

    /// ¿Puede la entidad empezar a contar su tiempo? Process espera su turno en el recurso y
    /// Batch a juntar sus entidades.
    pub(super) fn ready(&mut self, seq: &Sequence, i: usize, step: &Step) -> bool {
        match step.kind {
            StepKind::Module => self.seize(i, step),
            StepKind::Batch => self.group(seq, i, step),
            StepKind::Transport => self.trip_picked(),
            _ => true,
        }
    }

    fn seize(&mut self, i: usize, step: &Step) -> bool {
        // Con calendario, la capacidad es la del turno (0 fuera de él; ADR 0012); un equipo en
        // falla, en mantenimiento o fuera de turno no atiende.
        let mfg = &self.project.manufacturing;
        let capacity = mfg
            .calendar_of(&step.id)
            .map_or(step.params.capacity.max(1), |c| {
                c.capacity_at(&mfg.clock, self.sim_time_s)
            });
        let down = step.params.resource.as_ref().is_some_and(|e| {
            self.project.equipment(e).is_some_and(|q| {
                matches!(
                    q.state,
                    EquipmentState::Fault | EquipmentState::Maintenance | EquipmentState::OffShift
                )
            })
        });
        // Equipo listo pero sin nadie en turno para atenderlo: paro «sin operador».
        if let Some(e) = step.params.resource.clone()
            && !down
        {
            let waiting = self.run.as_ref().is_some_and(|r| !r.entity.seized);
            let cause =
                (capacity == 0 && waiting).then_some(crate::manufacturing::Cause::NoOperator);
            let now = self.manufacturing().machine(&e).and_then(|m| m.down);
            if now == cause || now.is_none_or(|c| c == crate::manufacturing::Cause::NoOperator) {
                self.set_down(&e, cause);
            }
        }
        let Some(r) = &mut self.run else { return false };
        if r.entity.seized {
            return true;
        }
        let (busy, _) = r.at(i);
        if down || busy >= capacity {
            return false;
        }
        r.entity.seized = true;
        r.entity.delay_s = step.params.duration.map_or(0.0, |d| d.sample(&mut r.rng));
        if let Some(e) = step.params.resource.clone()
            && self
                .project
                .equipment(&e)
                .is_some_and(|q| q.state == EquipmentState::Off)
            && let Ok((source, kind)) = self.operate(&e, EquipmentState::On)
        {
            self.emit(source, Severity::Info, kind);
            if let Some(r) = &mut self.run {
                r.turned_on.push(e);
            }
        }
        true
    }

    /// Al salir de un Process suelta el recurso; si nadie más lo usa, apaga su equipo.
    pub(super) fn leave(&mut self, step: &Step, i: usize) {
        if step.kind != StepKind::Module {
            return;
        }
        if let Some(e) = &step.params.resource {
            self.count_made(e, 1, 1, 0);
        }
        let Some(r) = &mut self.run else { return };
        r.entity.seized = false;
        let still = r.at(i).0 > 0;
        if let Some(e) = step.params.resource.clone()
            && !still
            && self
                .project
                .equipment(&e)
                .is_some_and(|q| q.state == EquipmentState::On)
            && let Ok((source, kind)) = self.operate(&e, EquipmentState::Off)
        {
            self.emit(source, Severity::Info, kind);
        }
    }

    /// Proceso predefinido: entra a la secuencia llamada y vuelve al terminarla.
    fn call(&mut self, seq: &Sequence, i: usize, step: &Step) -> Entry {
        let Some(id) = step.params.call.clone() else {
            return Entry::Fail(format!("«{}» no dice qué secuencia ejecutar", step.label));
        };
        let Some(start) = self.project.sequence(&id).map(|s| s.start_index()) else {
            return Entry::Fail(format!("la secuencia {id} no existe"));
        };
        let Some(r) = &mut self.run else {
            return Entry::Moved;
        };
        if id == seq.id || r.stack.iter().any(|(s, ..)| s == &id) || !r.others.is_empty() {
            return Entry::Fail(format!(
                "«{}» no puede llamar a {id} ahora (se llamaría a sí misma o hay entidades en curso)",
                step.label
            ));
        }
        let done = std::mem::take(&mut r.done);
        r.stack.push((seq.id.clone(), i, seq.next_index(i), done));
        r.sequence_id = id;
        r.step = start.unwrap_or(usize::MAX);
        r.restart();
        Entry::Moved
    }

    pub(super) fn apply_actions(&mut self, step: &Step) -> Result<(), String> {
        for a in &step.actions {
            let to = if a.turn_on {
                EquipmentState::On
            } else {
                EquipmentState::Off
            };
            let current = self.project.equipment(&a.equipment_id).map(|e| e.state);
            // Apagar algo que ya no está encendido (bloqueado, en falla) no es un error del paso.
            let done = current == Some(to)
                || (!a.turn_on && current.is_some_and(|s| s != EquipmentState::On));
            if done {
                continue;
            }
            let (source, kind) = self
                .operate(&a.equipment_id, to)
                .map_err(|e| e.to_string())?;
            self.emit(source, Severity::Info, kind);
            if a.turn_on
                && let Some(r) = &mut self.run
            {
                r.turned_on.push(a.equipment_id.clone());
            }
        }
        Ok(())
    }
}
