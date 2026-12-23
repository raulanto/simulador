//! Órdenes de la línea de envasado y su cierre (ADR 0013): apartar insumos al empezar,
//! consumir lo usado al terminar, liberar el resto y dar de alta el producto terminado.

use super::inventory::Entry;
use super::{Change, Plant};
use crate::command::CommandError;
use crate::equipment::EquipmentState as S;
use crate::event::{EventKind, MaterialEvent, PackagingEvent as Ev, Severity};
use crate::id::ElementId;
use crate::materials::MovementKind;
use crate::packaging::{LineRun, LineState, PackagingCommand, Role, StationRun};
use crate::sequence::Rng;
use crate::stage::Stage;
use crate::transport::{MoveKind, Payload};

impl Plant {
    pub fn packaging(&self) -> &LineRun {
        &self.pack
    }

    pub(super) fn packaging_command(
        &mut self,
        c: &PackagingCommand,
    ) -> Result<Change, CommandError> {
        match c {
            PackagingCommand::Start { liters } => self.start_line(*liters),
            PackagingCommand::Stop => {
                if !self.pack.running() {
                    return Err(CommandError::InvalidParameter(
                        "la línea de envasado no está en marcha".into(),
                    ));
                }
                Ok(self.finish_line())
            }
        }
    }

    fn start_line(&mut self, liters: Option<f64>) -> Result<Change, CommandError> {
        let k = self.project.packaging.clone();
        if k.is_empty() {
            return Err(CommandError::InvalidParameter(
                "el proyecto no tiene línea de envasado".into(),
            ));
        }
        if let Some(why) = crate::packaging::problems(&self.project, &k)
            .into_iter()
            .next()
        {
            return Err(CommandError::InvalidParameter(why));
        }
        if self.pack.running() {
            return Err(CommandError::InvalidParameter(
                "la línea ya está envasando".into(),
            ));
        }
        let has_e8 = self.project.stage_def(Stage::E8ReadyForPackaging).is_some();
        if has_e8 && self.stage != Stage::E8ReadyForPackaging {
            return Err(CommandError::WrongStage(
                "envasar en E8 · Listo para envasado",
            ));
        }
        let b = self.project.open_batch().cloned().ok_or_else(|| {
            CommandError::InvalidParameter("no hay un lote abierto que envasar".into())
        })?;
        let liters = match liters {
            Some(l) => l,
            None => self
                .project
                .recipe(&b.recipe_id)
                .map_or(0.0, |r| r.volume_l),
        };
        if !(liters.is_finite() && liters > 0.0) {
            return Err(CommandError::InvalidParameter(
                "los litros deben ser mayores que cero".into(),
            ));
        }
        let planned = k.bottles_for(liters);
        if planned == 0 {
            return Err(CommandError::InvalidParameter(
                "no alcanza para una botella".into(),
            ));
        }
        let today = self.today();
        let mut plan = Vec::new();
        for (material, q) in k.needs(planned) {
            let policy = self.project.pick_policy(&material);
            plan.extend(self.project.inventory.pick(&material, q, today, policy)?);
        }
        for p in &plan {
            self.record(Entry {
                kind: MovementKind::Reservation,
                lot: &p.lot_id,
                quantity: p.quantity,
                batch: Some(&b.id),
                stage: Some(Stage::E8ReadyForPackaging),
                reason: "Envasado",
            });
            let kind = MaterialEvent::Reserved {
                batch: b.code.clone(),
                quantity: p.quantity,
            };
            self.emit(p.lot_id.clone(), Severity::Info, EventKind::Material(kind));
        }
        let seed = self.project.settings.simulation.seed;
        self.pack = LineRun {
            state: LineState::Running,
            batch_id: Some(b.id.clone()),
            planned,
            liters_left: liters,
            from_s: self.sim_time_s,
            stations: k
                .stations
                .iter()
                .map(|s| StationRun {
                    setup_left_s: s.setup_min * 60.0,
                    ..StationRun::default()
                })
                .collect(),
            rng: Some(Rng::seeded(&format!("{seed}/envasado/{}", b.code))),
            ..LineRun::default()
        };
        for s in &k.stations {
            if self
                .project
                .equipment(&s.equipment_id)
                .is_some_and(|e| e.state == S::Off)
            {
                self.set_state(&s.equipment_id, S::On);
                self.emit(
                    s.equipment_id.clone(),
                    Severity::Info,
                    EventKind::EquipmentStateChanged {
                        from: S::Off,
                        to: S::On,
                    },
                );
            }
        }
        Ok((
            ElementId::new("envasado"),
            EventKind::Packaging(Ev::Started {
                batch: b.code,
                bottles: planned,
            }),
        ))
    }

    /// Lo que gastó cada insumo hasta ahora.
    fn used(&self) -> Vec<(ElementId, f64)> {
        let k = &self.project.packaging;
        let mut out: Vec<(ElementId, f64)> = Vec::new();
        let mut add = |m: ElementId, q: f64| match out.iter_mut().find(|o| o.0 == m) {
            Some(o) => o.1 += q,
            None => out.push((m, q)),
        };
        for (i, r) in self.pack.stations.iter().enumerate() {
            let Some(s) = k.stations.get(i) else { continue };
            // La encajonadora gasta una caja por caja hecha, no por botella que entra.
            let units = if s.role == Role::CasePacker {
                r.made
            } else {
                r.taken
            };
            if let Some((m, per)) = k.input_of(i) {
                add(m, units as f64 * per);
            }
            if s.role == Role::Filler
                && let Some(co2) = &k.co2_id
            {
                add(co2.clone(), r.taken as f64 * k.co2_kg_per_bottle);
            }
        }
        out
    }

    pub(super) fn finish_line(&mut self) -> Change {
        let k = self.project.packaging.clone();
        let batch_id = self
            .pack
            .batch_id
            .clone()
            .unwrap_or_else(|| ElementId::new("?"));
        let code = self
            .project
            .batch(&batch_id)
            .map_or(batch_id.0.clone(), |b| b.code.clone());
        let mut reserved: Vec<(ElementId, f64)> = k.needs(self.pack.planned);
        for (material, used) in self.used() {
            let mut left = used;
            for p in self.project.inventory.reserved_for(&batch_id, &material) {
                if left <= 1e-9 {
                    break;
                }
                let q = p.quantity.min(left);
                left -= q;
                self.record(Entry {
                    kind: MovementKind::Consumption,
                    lot: &p.lot_id,
                    quantity: q,
                    batch: Some(&batch_id),
                    stage: Some(Stage::E8ReadyForPackaging),
                    reason: "Envasado",
                });
                let kind = MaterialEvent::Consumed {
                    batch: code.clone(),
                    quantity: q,
                    stage: Stage::E8ReadyForPackaging,
                    into: None,
                };
                self.emit(p.lot_id.clone(), Severity::Info, EventKind::Material(kind));
                self.check_reorder(&p.lot_id);
            }
            if let Some(r) = reserved.iter_mut().find(|r| r.0 == material) {
                r.1 -= used - left;
            }
        }
        // Libera lo apartado para el envasado y no usado.
        for (material, mut left) in reserved {
            for p in self.project.inventory.reserved_for(&batch_id, &material) {
                if left <= 1e-9 {
                    break;
                }
                let q = p.quantity.min(left);
                left -= q;
                self.record(Entry {
                    kind: MovementKind::Release,
                    lot: &p.lot_id,
                    quantity: q,
                    batch: Some(&batch_id),
                    stage: Some(Stage::E8ReadyForPackaging),
                    reason: "Envasado",
                });
                let kind = MaterialEvent::Released {
                    batch: code.clone(),
                    quantity: q,
                };
                self.emit(p.lot_id.clone(), Severity::Info, EventKind::Material(kind));
            }
        }
        self.draw(0.0);
        let lot = self.finished_goods(&batch_id, &code);
        // Con red, las tarimas van al almacén o al embarque en su viaje (ADR 0015).
        if let Some(lot_id) = lot.clone()
            && let Some(rule) = self
                .project
                .transport
                .rule(MoveKind::FinishedGoods)
                .cloned()
            && !rule.location.trim().is_empty()
        {
            let payload = Payload::Transfer {
                lot_id: lot_id.clone(),
                location: rule.location,
            };
            self.request_move(
                MoveKind::FinishedGoods,
                format!("producto terminado {lot_id}"),
                payload,
            );
        }
        for s in &k.stations {
            self.set_down(&s.equipment_id, None);
            if self
                .project
                .equipment(&s.equipment_id)
                .is_some_and(|e| e.state == S::On)
            {
                self.set_state(&s.equipment_id, S::Off);
                self.emit(
                    s.equipment_id.clone(),
                    Severity::Info,
                    EventKind::EquipmentStateChanged {
                        from: S::On,
                        to: S::Off,
                    },
                );
            }
        }
        let r = &mut self.pack;
        r.state = LineState::Done;
        r.to_s = Some(self.sim_time_s);
        r.lot_id = lot.clone();
        let ev = Ev::Finished {
            batch: code,
            bottles: r.bottles,
            cases: r.cases,
            pallets: r.pallets,
            rejected: r.rejected,
            scrap_l: r.scrap_l,
            lot,
        };
        (ElementId::new("envasado"), EventKind::Packaging(ev))
    }
}
