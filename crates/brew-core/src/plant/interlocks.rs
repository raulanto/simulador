//! Interbloqueos en marcha: veredicto con las lecturas actuales (combinación Y u O, ruta segura
//! ante lecturas no confiables NE 107 y alertas críticas), permiso de arranque, disparo con
//! retardo, enclavamiento con rearme manual y puenteo temporal que vence solo. Las órdenes
//! (rearmar, puentear) están en `command.rs`.

mod command;

use std::collections::BTreeMap;

use super::Plant;
use crate::condition::{Condition, check_all};
use crate::equipment::EquipmentState;
use crate::event::{EventKind, SafetyEvent, Severity};
use crate::id::ElementId;
use crate::interlock::{BadSignal, Combine, Interlock, InterlockStatus, TripAction};

/// Veredicto de una condición o de un interbloqueo: `Err` dice por qué no se cumple.
pub type Verdict = Result<(), String>;

/// Lo que recuerda cada interbloqueo entre pasos.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Runtime {
    failing_since: Option<f64>,
    tripped: bool,
    latched: bool,
    /// Último veredicto con todas sus lecturas confiables (para `BadSignal::Hold`).
    last_ok: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            failing_since: None,
            tripped: false,
            latched: false,
            last_ok: true,
        }
    }
}

pub(super) type Runtimes = BTreeMap<ElementId, Runtime>;

impl Plant {
    fn bad(&self, c: &Condition) -> bool {
        c.sensor()
            .is_some_and(|s| !self.diagnosis(s).status.reliable())
    }

    fn tag(&self, s: &ElementId) -> String {
        self.project
            .sensor(s)
            .map_or(s.0.clone(), |s| s.tag.clone())
    }

    fn runtime(&self, il: &Interlock) -> Runtime {
        self.interlocks.get(&il.id).cloned().unwrap_or_default()
    }

    fn bypassed(&self, il: &Interlock) -> bool {
        il.bypass
            .as_ref()
            .is_some_and(|b| b.until_s > self.sim_time_s)
    }

    /// Veredicto con las lecturas de ahora, sin retardo, enclavamiento ni puenteo.
    pub fn interlock_check(&self, il: &Interlock) -> Result<(), String> {
        let ctx = self.context(0.0);
        let fail = |r: String| Err(format!("{} ({r})", il.description));
        if let Some(s) = il
            .conditions
            .iter()
            .find(|c| self.bad(c))
            .and_then(Condition::sensor)
        {
            let status = self.diagnosis(s).status;
            let why = format!(
                "lectura no confiable de {}: NE 107 {}, {}",
                self.tag(s),
                status.code(),
                status.label().to_lowercase()
            );
            match il.on_bad_signal {
                BadSignal::Trip => return fail(why),
                BadSignal::Hold if !self.runtime(il).last_ok => {
                    return fail(format!("{why}; se mantiene el disparo"));
                }
                _ => {}
            }
        }
        let usable: Vec<Condition> = il
            .conditions
            .iter()
            .filter(|c| !self.bad(c))
            .cloned()
            .collect();
        let verdict = match il.combine {
            Combine::All => check_all(&usable, &ctx),
            Combine::Any if usable.is_empty() => Ok(()),
            Combine::Any => {
                let reasons: Vec<String> =
                    usable.iter().filter_map(|c| c.check(&ctx).err()).collect();
                if reasons.len() < usable.len() {
                    Ok(())
                } else {
                    Err(reasons.join(" o "))
                }
            }
        };
        verdict.or_else(fail)?;
        // Una alerta crítica en un sensor del que depende el interbloqueo lo dispara.
        match usable
            .iter()
            .filter_map(Condition::sensor)
            .find(|s| self.alerts.has_open_critical(s))
        {
            Some(s) => fail(format!("alerta crítica en {}", self.tag(s))),
            None => Ok(()),
        }
    }

    /// Cada condición en palabras con su veredicto ahora, y el del conjunto: la vista previa
    /// del editor, también para un interbloqueo que todavía no se guarda.
    pub fn interlock_preview(&self, il: &Interlock) -> (Vec<(String, Verdict)>, Verdict) {
        let ctx = self.context(0.0);
        let each = il
            .conditions
            .iter()
            .map(|c| (c.describe(&self.project), c.check(&ctx)))
            .collect();
        (each, self.interlock_check(il))
    }

    pub fn interlock_state(&self, il: &Interlock) -> InterlockStatus {
        let rt = self.runtime(il);
        if self.bypassed(il) {
            return InterlockStatus::Bypassed;
        }
        let check = self.interlock_check(il);
        if rt.latched {
            return InterlockStatus::Latched {
                ready: check.is_ok(),
            };
        }
        match check {
            Err(r) if rt.tripped => InterlockStatus::Tripped(r),
            Err(r) => InterlockStatus::Pending(r),
            Ok(()) => InterlockStatus::Ok,
        }
    }

    fn blocking<'a>(&'a self, id: &'a ElementId) -> impl Iterator<Item = &'a Interlock> + 'a {
        self.project
            .interlocks
            .iter()
            .filter(move |i| &i.equipment_id == id && i.action == TripAction::Block)
            .filter(|i| !self.bypassed(i))
    }

    /// Si el equipo puede encender ahora; `Err` dice por qué no.
    pub fn interlock_status(&self, id: &ElementId) -> Result<(), String> {
        if self.emergency {
            return Err("paro de emergencia activo".into());
        }
        for il in self.blocking(id) {
            if self.runtime(il).latched {
                return Err(format!("{}: enclavado, requiere rearme", il.description));
            }
            self.interlock_check(il)?;
        }
        Ok(())
    }

    /// Por qué debe seguir bloqueado un equipo en marcha: un interbloqueo disparado (pasado su
    /// retardo) o enclavado.
    fn running_block(&self, id: &ElementId) -> Option<String> {
        self.blocking(id).find_map(|il| {
            let rt = self.runtime(il);
            (rt.tripped || rt.latched).then(|| {
                self.interlock_check(il)
                    .err()
                    .unwrap_or_else(|| format!("{}: enclavado, requiere rearme", il.description))
            })
        })
    }

    /// Un paso: vencen los puenteos, cada interbloqueo cuenta su retardo, y un equipo
    /// encendido con uno disparado queda bloqueado; al despejarse pasa a apagado.
    pub(super) fn trip_interlocks(&mut self) {
        let now = self.sim_time_s;
        for i in 0..self.project.interlocks.len() {
            if self.project.interlocks[i]
                .bypass
                .as_ref()
                .is_some_and(|b| b.until_s <= now)
            {
                self.project.interlocks[i].bypass = None;
                let source = self.project.interlocks[i].equipment_id.clone();
                self.emit(
                    source,
                    Severity::Warning,
                    EventKind::Safety(SafetyEvent::BypassEnded { expired: true }),
                );
            }
        }
        for il in self.project.interlocks.clone() {
            let verdict = self.interlock_check(&il);
            let reliable = !il.conditions.iter().any(|c| self.bad(c));
            let bypassed = self.bypassed(&il);
            let mut rt = self.runtime(&il);
            if reliable {
                rt.last_ok = verdict.is_ok();
            }
            let mut events = Vec::new();
            match verdict {
                Err(reason) if !bypassed => {
                    let since = *rt.failing_since.get_or_insert(now);
                    if !rt.tripped && now - since >= il.delay_s {
                        rt.tripped = true;
                        if il.action == TripAction::Warn {
                            events.push(SafetyEvent::InterlockWarned {
                                reason: reason.clone(),
                            });
                        }
                        if il.latch && !rt.latched {
                            rt.latched = true;
                            events.push(SafetyEvent::InterlockLatched { reason });
                        }
                    }
                }
                _ => {
                    rt.failing_since = None;
                    rt.tripped = false;
                }
            }
            self.interlocks.insert(il.id.clone(), rt);
            for e in events {
                self.emit(
                    il.equipment_id.clone(),
                    Severity::Warning,
                    EventKind::Safety(e),
                );
            }
        }
        let watched: Vec<(ElementId, EquipmentState)> = self
            .project
            .equipment
            .iter()
            .filter(|e| matches!(e.state, EquipmentState::On | EquipmentState::Blocked))
            .map(|e| (e.id.clone(), e.state))
            .collect();
        for (id, state) in watched {
            match (state, self.running_block(&id)) {
                (EquipmentState::On, Some(reason)) => {
                    self.set_state(&id, EquipmentState::Blocked);
                    self.emit(
                        id,
                        Severity::Warning,
                        EventKind::InterlockTripped { reason },
                    );
                }
                (EquipmentState::Blocked, None) => {
                    self.set_state(&id, EquipmentState::Off);
                    self.emit(id, Severity::Info, EventKind::InterlockCleared);
                }
                _ => {}
            }
        }
    }
}
