//! Lotes de producción: reserva al crear, consumo al entrar a cada etapa, cierre con KPIs.

use super::inventory::Entry;
use super::{Change, Plant};
use crate::command::CommandError;
use crate::equipment::EquipmentKind;
use crate::event::{BatchEvent, EventKind, MaterialEvent, Severity};
use crate::id::ElementId;
use crate::kpi::{KpiInput, compute};
use crate::materials::{MaterialError, MovementKind, Pick};
use crate::module::{Brewing, ProcessModule};
use crate::production::{Batch, BatchCommand, BatchStatus};
use crate::sensor::SensorKind;
use crate::stage::Stage;

impl Plant {
    pub(super) fn batch(&mut self, c: &BatchCommand) -> Result<Change, CommandError> {
        match c {
            BatchCommand::Create { recipe_id } => self.create_batch(recipe_id),
            BatchCommand::Cancel { batch_id } => {
                let code = self.open(batch_id)?;
                self.release_all(batch_id, &code);
                self.set_status(batch_id, BatchStatus::Cancelled);
                Ok((
                    batch_id.clone(),
                    EventKind::Batch(BatchEvent::Cancelled { code }),
                ))
            }
            BatchCommand::Close { batch_id } => {
                let code = self.open(batch_id)?;
                if self.stage != self.project.last_stage() {
                    return Err(CommandError::WrongStage(
                        "cerrar un lote en la última etapa (E9 · Cierre del lote en la cervecería)",
                    ));
                }
                self.release_all(batch_id, &code);
                let kpis = self.kpis(batch_id);
                let now = self.sim_time_s;
                if let Some(b) = self.project.batches.iter_mut().find(|b| &b.id == batch_id) {
                    b.status = BatchStatus::Closed;
                    b.ended_s = Some(now);
                    b.kpis = kpis;
                }
                Ok((
                    batch_id.clone(),
                    EventKind::Batch(BatchEvent::Closed { code }),
                ))
            }
        }
    }

    fn create_batch(&mut self, recipe_id: &ElementId) -> Result<Change, CommandError> {
        if let Some(b) = self.project.open_batch() {
            return Err(CommandError::BatchOpen(b.code.clone()));
        }
        if self.stage != self.project.first_stage() {
            return Err(CommandError::WrongStage(
                "crear un lote en la primera etapa (E0 · Preparación en la cervecería)",
            ));
        }
        let recipe = self
            .project
            .recipe(recipe_id)
            .cloned()
            .ok_or_else(|| CommandError::UnknownRecipe(recipe_id.clone()))?;
        // Todo o nada: primero se calcula cada línea, después se aparta.
        let today = self.today();
        let mut plan: Vec<Pick> = Vec::new();
        for (material, quantity) in totals(&recipe.lines) {
            let policy = self.project.pick_policy(&material);
            plan.extend(
                self.project
                    .inventory
                    .pick(&material, quantity, today, policy)?,
            );
        }
        let n = self.project.batches.len() + 1;
        let id = ElementId::new(format!("b-{n:04}"));
        let code = format!("B-{n:04}");
        self.project.batches.push(Batch {
            id: id.clone(),
            code: code.clone(),
            recipe_id: recipe_id.clone(),
            status: BatchStatus::Open,
            created_by: self.user_or_plant(),
            created_at: self.wall_time,
            started_s: self.sim_time_s,
            ended_s: None,
            first_event: self.log.all().len() as u64,
            og_density: None,
            kpis: None,
        });
        for p in &plan {
            self.record(Entry {
                kind: MovementKind::Reservation,
                lot: &p.lot_id,
                quantity: p.quantity,
                batch: Some(&id),
                stage: None,
                reason: "",
            });
            let kind = MaterialEvent::Reserved {
                batch: code.clone(),
                quantity: p.quantity,
            };
            self.emit(p.lot_id.clone(), Severity::Info, EventKind::Material(kind));
        }
        Ok((
            id,
            EventKind::Batch(BatchEvent::Created {
                code,
                recipe: recipe.name,
            }),
        ))
    }

    fn open(&self, batch_id: &ElementId) -> Result<String, CommandError> {
        let b = self
            .project
            .batch(batch_id)
            .ok_or_else(|| CommandError::UnknownBatch(batch_id.clone()))?;
        if b.status != BatchStatus::Open {
            return Err(CommandError::BatchNotOpen(b.code.clone()));
        }
        Ok(b.code.clone())
    }

    fn set_status(&mut self, id: &ElementId, s: BatchStatus) {
        if let Some(b) = self.project.batches.iter_mut().find(|b| &b.id == id) {
            b.status = s;
        }
    }

    fn release_all(&mut self, batch: &ElementId, code: &str) {
        let lots: Vec<ElementId> = self
            .project
            .inventory
            .lots
            .iter()
            .map(|l| l.id.clone())
            .collect();
        for lot in lots {
            let q = self.project.inventory.reserved(&lot, Some(batch));
            if q > 1e-9 {
                self.record(Entry {
                    kind: MovementKind::Release,
                    lot: &lot,
                    quantity: q,
                    batch: Some(batch),
                    stage: None,
                    reason: "",
                });
                let kind = MaterialEvent::Released {
                    batch: code.into(),
                    quantity: q,
                };
                self.emit(lot, Severity::Info, EventKind::Material(kind));
            }
        }
    }

    /// Por qué no se puede entrar a `to` por falta de material, si el proyecto tiene recetas.
    pub(super) fn materials_blocker(&self, to: Stage) -> Option<String> {
        if self.project.recipes.is_empty() {
            return None;
        }
        let Some(b) = self.project.open_batch() else {
            return Some("no hay un lote de producción con su material reservado".into());
        };
        let recipe = self.project.recipe(&b.recipe_id)?;
        for line in Brewing.consumption(recipe, to) {
            let have: f64 = self
                .project
                .inventory
                .reserved_for(&b.id, &line.material_id)
                .iter()
                .map(|p| p.quantity)
                .sum();
            if have + 1e-9 < line.quantity {
                let name = self
                    .project
                    .inventory
                    .material(&line.material_id)
                    .map_or(line.material_id.0.clone(), |m| m.name.clone());
                return Some(format!(
                    "falta {name} reservado para {}: {have:.3} de {:.3}",
                    self.project.stage_code(to),
                    line.quantity
                ));
            }
        }
        None
    }

    /// Al entrar a una etapa, el lote abierto consume lo que su receta pide ahí.
    pub(super) fn consume_for(&mut self, to: Stage) {
        let Some(b) = self.project.open_batch().cloned() else {
            return;
        };
        // Densidad original: al entrar a la fermentación de la cervecería (id 6).
        if to == Stage::E6Fermentation {
            let og = self.reading_on(EquipmentKind::Fermenter, SensorKind::Density);
            if let Some(batch) = self.project.batches.iter_mut().find(|x| x.id == b.id) {
                batch.og_density = og;
            }
        }
        let Some(recipe) = self.project.recipe(&b.recipe_id).cloned() else {
            return;
        };
        for line in Brewing.consumption(&recipe, to) {
            let mut left = line.quantity;
            for p in self
                .project
                .inventory
                .reserved_for(&b.id, &line.material_id)
            {
                if left <= 1e-9 {
                    break;
                }
                let q = p.quantity.min(left);
                left -= q;
                self.record(Entry {
                    kind: MovementKind::Consumption,
                    lot: &p.lot_id,
                    quantity: q,
                    batch: Some(&b.id),
                    stage: Some(to),
                    reason: "",
                });
                let kind = MaterialEvent::Consumed {
                    batch: b.code.clone(),
                    quantity: q,
                    stage: to,
                    into: line.into.clone(),
                };
                self.emit(p.lot_id.clone(), Severity::Info, EventKind::Material(kind));
                self.check_reorder(&p.lot_id);
            }
            if left > 1e-9 {
                let err = MaterialError::Shortage {
                    material: line.material_id.clone(),
                    needed: line.quantity,
                    available: line.quantity - left,
                };
                let kind = BatchEvent::Short {
                    code: b.code.clone(),
                    reason: err.to_string(),
                };
                self.emit(b.id.clone(), Severity::Warning, EventKind::Batch(kind));
            }
        }
    }

    /// Primera lectura de un sensor de `sensor` montado en un equipo de tipo `kind`.
    fn reading_on(&self, kind: EquipmentKind, sensor: SensorKind) -> Option<f64> {
        self.project.sensors.iter().find_map(|s| {
            let on = self.project.equipment(&s.equipment_id)?.kind == kind;
            if on && s.kind == sensor {
                self.readings.get(&s.id).copied()
            } else {
                None
            }
        })
    }

    /// KPIs de un lote con lo medido hasta ahora; los guardados si ya se cerró.
    pub fn kpis(&self, batch_id: &ElementId) -> Option<crate::kpi::Kpis> {
        let b = self.project.batch(batch_id)?;
        if let Some(k) = &b.kpis {
            return Some(k.clone());
        }
        let first = (b.first_event as usize).min(self.log.all().len());
        Some(compute(&KpiInput {
            project: &self.project,
            inventory: &self.project.inventory,
            recipe: self.project.recipe(&b.recipe_id),
            batch_id,
            events: &self.log.all()[first..],
            start_s: b.started_s,
            end_s: self.sim_time_s,
            liters: self.reading_on(EquipmentKind::BrightTank, SensorKind::Level),
            og_density: b.og_density,
        }))
    }
}

/// Cantidad total por material de las líneas de la receta, en orden de aparición.
fn totals(lines: &[crate::production::RecipeLine]) -> Vec<(ElementId, f64)> {
    let mut out: Vec<(ElementId, f64)> = Vec::new();
    for l in lines {
        match out.iter_mut().find(|(m, _)| m == &l.material_id) {
            Some((_, q)) => *q += l.quantity,
            None => out.push((l.material_id.clone(), l.quantity)),
        }
    }
    out
}
