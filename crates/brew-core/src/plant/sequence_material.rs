//! Nodos que tocan el almacén y los lotes: Create recibe material (lote interno en cuarentena),
//! Almacenamiento y Dispose dictaminan o devuelven el lote de la entidad y Batch crea el lote de
//! producción reservando su receta. Van por los mismos caminos que los comandos y dejan su evento.

use super::sequence_step::Entry;
use super::{Change, Plant};
use crate::command::CommandError;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::materials::{Inspection, InventoryCommand};
use crate::production::BatchCommand;
use crate::sequence::{Disposal, Sequence, Step};

impl Plant {
    /// Aplica un cambio del dominio pedido por un nodo y deja su evento.
    pub(super) fn by_node(
        &mut self,
        done: Result<Change, CommandError>,
    ) -> Result<ElementId, String> {
        let (source, kind) = done.map_err(|e| e.to_string())?;
        let severity = super::severity_of(&kind);
        self.emit(source.clone(), severity, kind);
        Ok(source)
    }

    pub(super) fn note(&mut self, i: usize, text: String) {
        let Some(source) = self.run.as_ref().map(|r| r.sequence_id.clone()) else {
            return;
        };
        self.emit(
            source,
            Severity::Info,
            EventKind::NodeNote { index: i, text },
        );
    }

    pub(super) fn group(&mut self, seq: &Sequence, i: usize, step: &Step) -> bool {
        let n = step.params.count.max(1);
        let Some(r) = &mut self.run else { return false };
        if r.entity.grouped == 0 {
            let (s, q) = r.at(i);
            if s + q < n {
                return false;
            }
            // Esta entidad se queda con las demás que esperaban aquí.
            let waiting = r
                .others
                .iter_mut()
                .filter(|t| t.step == i && t.entity.grouped == 0);
            for t in waiting.take(n as usize - 1) {
                t.step = usize::MAX;
            }
            r.entity.grouped = n;
            if let Some(recipe_id) = step.params.recipe_id.clone() {
                let done = self.batch(&BatchCommand::Create { recipe_id });
                match self.by_node(done) {
                    Ok(batch) => {
                        if let Some(r) = &mut self.run {
                            r.entity.attrs.push(("lote de producción".into(), batch.0));
                        }
                    }
                    Err(reason) => {
                        let source = seq.id.clone();
                        self.branch(seq, source, reason, seq.fail_index(i), false);
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Registra las llegadas que faltan y recibe el material de esta entidad.
    pub(super) fn create(&mut self, i: usize, step: &Step) -> Entry {
        let p = &step.params;
        if let Some(r) = &mut self.run
            && !r.arrivals.iter().any(|a| a.step == i)
        {
            r.arrivals.push(crate::sequence::Arrival {
                step: i,
                left: p.count.max(1) - 1,
                every_s: p.interval_s.max(0.0),
                wait_s: p.interval_s.max(0.0),
                every: p.interarrival,
                kind: step.label.clone(),
            });
            r.entity.kind = step.label.clone();
            if let Some(d) = p.interarrival
                && let Some(a) = r.arrivals.last_mut()
            {
                a.wait_s = d.sample(&mut r.rng);
            }
        }
        let Some(material_id) = p.material_id.clone() else {
            return Entry::Next;
        };
        let Some(supplier_id) = p.supplier_id.clone() else {
            return Entry::Fail(format!("«{}» no tiene proveedor", step.label));
        };
        let (seq, n) = self.run.as_ref().map_or((String::new(), 0), |r| {
            (r.sequence_id.0.clone(), r.entity.id)
        });
        let receive = InventoryCommand::Receive {
            material_id,
            supplier_id,
            document: format!("SIM-{seq}-{n}"),
            supplier_lot: format!("SIM-{n:03}"),
            quantity: p.quantity,
            expires: None,
            location: p.location.clone(),
            order: None,
            unit_cost: None,
        };
        let done = self.inventory(&receive);
        match self.by_node(done) {
            Ok(lot) => {
                if let Some(r) = &mut self.run {
                    r.entity.lot = Some(lot);
                    r.entity.quantity = p.quantity;
                }
                Entry::Next
            }
            Err(e) => Entry::Fail(e),
        }
    }

    /// Entidades que llegan a cada Create según su intervalo.
    pub(super) fn arrive(&mut self, dt_s: f64) {
        let Some(r) = &mut self.run else { return };
        let mut due = Vec::new();
        let rng = &mut r.rng;
        for a in r.arrivals.iter_mut().filter(|a| a.left > 0) {
            a.wait_s -= dt_s;
            // Con llegadas sorteadas pueden caer varias en un paso.
            while a.left > 0 && a.wait_s <= 0.0 {
                a.left -= 1;
                a.wait_s += match a.every {
                    Some(d) => d.sample(rng),
                    None => a.every_s.max(dt_s),
                };
                due.push((a.step, a.kind.clone()));
            }
        }
        for (step, kind) in due {
            r.spawn(
                step,
                crate::sequence::Entity {
                    kind,
                    ..Default::default()
                },
            );
        }
    }

    pub(super) fn store(&mut self, i: usize, step: &Step) -> Entry {
        let p = &step.params;
        let lot = self.run.as_ref().and_then(|r| r.entity.lot.clone());
        if let (Some(lot_id), Some(result)) = (lot.clone(), p.inspection) {
            let inspect = InventoryCommand::Inspect {
                lot_id,
                result,
                notes: format!("Secuencia: «{}»", step.label),
            };
            let done = self.inventory(&inspect);
            if let Err(e) = self.by_node(done) {
                return Entry::Fail(e);
            }
        }
        if lot.is_none()
            && let Some(m) = &p.material_id
        {
            let have = self.project.inventory.available_of(m);
            if have + 1e-9 < p.quantity {
                return Entry::Fail(format!(
                    "hay {have:.3} de {m} y se necesitan {:.3}",
                    p.quantity
                ));
            }
        }
        self.note(
            i,
            format!(
                "«{}»: en {}",
                step.label,
                if p.location.is_empty() {
                    "almacén"
                } else {
                    &p.location
                }
            ),
        );
        Entry::Next
    }

    pub(super) fn dispose(&mut self, step: &Step) -> Entry {
        let lot = self
            .run
            .as_ref()
            .and_then(|r| r.entity.lot.clone().map(|l| (l, r.entity.quantity)));
        let reason = format!("Secuencia: «{}»", step.label);
        let done = match (step.params.disposal, lot) {
            (Disposal::Rejected, Some((lot_id, _))) => {
                let done = self.inventory(&InventoryCommand::Inspect {
                    lot_id,
                    result: Inspection::Rejected,
                    notes: reason,
                });
                self.by_node(done)
            }
            (Disposal::Returned, Some((lot_id, quantity))) => {
                let done = self.inventory(&InventoryCommand::Return {
                    lot_id,
                    quantity,
                    reason,
                });
                self.by_node(done)
            }
            _ => Ok(ElementId::default()),
        };
        if let Err(e) = done {
            return Entry::Fail(e);
        }
        if let Some(r) = &mut self.run {
            r.jump(None);
        }
        Entry::Moved
    }
}
