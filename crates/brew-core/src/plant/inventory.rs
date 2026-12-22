//! Recepción, inspección, ajustes y devoluciones. Cada uno deja un movimiento inmutable y un
//! evento con origen en el lote interno.

use jiff::civil::Date;
use jiff::tz::TimeZone;

use super::{Change, PLANT_SOURCE, Plant};
use crate::command::CommandError;
use crate::event::{EventKind, MaterialEvent, UserId};
use crate::id::ElementId;
use crate::materials::{InventoryCommand, Lot, LotStatus, MaterialError, Movement, MovementKind};
use crate::stage::Stage;

/// Lo que se anota en un movimiento nuevo.
pub(super) struct Entry<'a> {
    pub kind: MovementKind,
    pub lot: &'a ElementId,
    pub quantity: f64,
    pub batch: Option<&'a ElementId>,
    pub stage: Option<Stage>,
    pub reason: &'a str,
}

fn positive(q: f64) -> Result<f64, MaterialError> {
    if q.is_finite() && q > 0.0 {
        Ok(q)
    } else {
        Err(MaterialError::InvalidQuantity)
    }
}

fn required(text: &str, what: &'static str) -> Result<String, MaterialError> {
    let t = text.trim();
    if t.is_empty() {
        Err(MaterialError::Missing(what))
    } else {
        Ok(t.into())
    }
}

impl Plant {
    /// Fecha de hoy según el reloj que pasó quien llama (UTC, para ser determinista).
    pub fn today(&self) -> Date {
        self.wall_time.to_zoned(TimeZone::UTC).date()
    }

    pub(super) fn user_or_plant(&self) -> UserId {
        self.actor.clone().unwrap_or(UserId(PLANT_SOURCE.into()))
    }

    pub(super) fn record(&mut self, e: Entry) {
        self.record_to(e, None);
    }

    pub(super) fn record_to(&mut self, e: Entry, to: Option<ElementId>) {
        let m = Movement {
            seq: self.project.inventory.movements().len() as u64,
            kind: e.kind,
            lot_id: e.lot.clone(),
            quantity: e.quantity,
            batch_id: e.batch.cloned(),
            stage: e.stage,
            reason: e.reason.into(),
            to,
            user: self.user_or_plant(),
            wall_time: self.wall_time,
            sim_time_s: self.sim_time_s,
        };
        self.project.inventory.record(m);
    }

    pub(super) fn inventory(&mut self, c: &InventoryCommand) -> Result<Change, CommandError> {
        let inv = &self.project.inventory;
        match c {
            InventoryCommand::Receive {
                material_id,
                supplier_id,
                document,
                supplier_lot,
                quantity,
                expires,
                location,
                order,
                unit_cost,
            } => {
                if unit_cost.is_some_and(|c| !c.is_finite() || c < 0.0) {
                    return Err(
                        MaterialError::Rule("el precio no puede ser negativo".into()).into(),
                    );
                }
                let material = inv
                    .material(material_id)
                    .ok_or_else(|| MaterialError::UnknownMaterial(material_id.clone()))?;
                inv.supplier(supplier_id)
                    .ok_or_else(|| MaterialError::UnknownSupplier(supplier_id.clone()))?;
                let quantity = positive(*quantity)?;
                let class = inv.class_of(material_id);
                let supplier_lot = match supplier_lot.trim() {
                    "" if class.is_some_and(|c| !c.requires_lot) => "S/L",
                    t => t,
                };
                if let Some(p) = crate::settings::supplier_lot_problem(supplier_lot) {
                    return Err(MaterialError::Rule(p).into());
                }
                if expires.is_none() && class.is_some_and(|c| c.requires_expiry) {
                    return Err(MaterialError::Missing("la caducidad (la pide la clase)").into());
                }
                let place = self.receiving_location(location, material_id)?;
                self.check_receipt_fits(&place, quantity)?;
                self.check_storage(material_id, &place)?;
                let inspect = self.project.inspection_required(material_id);
                let lot = Lot {
                    id: self.next_lot_code(material_id, &place),
                    material_id: material_id.clone(),
                    supplier_id: supplier_id.clone(),
                    supplier_lot: supplier_lot.into(),
                    document: required(document, "la factura o remisión")?,
                    order: order
                        .as_ref()
                        .map(|o| o.trim().to_string())
                        .filter(|o| !o.is_empty()),
                    expires: *expires,
                    location: place,
                    status: if inspect {
                        LotStatus::Quarantine
                    } else {
                        LotStatus::Approved
                    },
                    notes: String::new(),
                    received_by: self.user_or_plant(),
                    received_at: self.wall_time,
                    unit_cost: *unit_cost,
                    batch_id: None,
                };
                let kind = MaterialEvent::Received {
                    material: material.name.clone(),
                    quantity,
                    unit: material.unit.symbol().into(),
                    supplier_lot: lot.supplier_lot.clone(),
                    approved: !inspect,
                };
                let id = lot.id.clone();
                self.project.inventory.lots.push(lot);
                self.record(Entry {
                    kind: MovementKind::Receipt,
                    lot: &id,
                    quantity,
                    batch: None,
                    stage: None,
                    reason: "",
                });
                Ok((id, EventKind::Material(kind)))
            }
            InventoryCommand::Inspect {
                lot_id,
                result,
                notes,
            } => {
                let lot = self
                    .project
                    .inventory
                    .lots
                    .iter_mut()
                    .find(|l| &l.id == lot_id)
                    .ok_or_else(|| MaterialError::UnknownLot(lot_id.clone()))?;
                if lot.status != LotStatus::Quarantine {
                    return Err(MaterialError::AlreadyInspected(lot_id.clone()).into());
                }
                lot.status = (*result).into();
                lot.notes = notes.trim().into();
                let kind = MaterialEvent::Inspected {
                    status: lot.status,
                    notes: lot.notes.clone(),
                };
                if lot.status == LotStatus::Rejected {
                    self.quarantine_rejected(lot_id);
                }
                Ok((lot_id.clone(), EventKind::Material(kind)))
            }
            InventoryCommand::Adjust {
                lot_id,
                delta,
                reason,
            } => {
                inv.lot(lot_id)
                    .ok_or_else(|| MaterialError::UnknownLot(lot_id.clone()))?;
                let reason =
                    required(reason, "el motivo").map_err(|_| MaterialError::MissingReason)?;
                if !delta.is_finite() || *delta == 0.0 {
                    return Err(MaterialError::InvalidQuantity.into());
                }
                self.keeps_reserved(lot_id, *delta)?;
                self.record(Entry {
                    kind: MovementKind::Adjustment,
                    lot: lot_id,
                    quantity: *delta,
                    batch: None,
                    stage: None,
                    reason: &reason,
                });
                self.check_reorder(lot_id);
                Ok((
                    lot_id.clone(),
                    EventKind::Material(MaterialEvent::Adjusted {
                        delta: *delta,
                        reason,
                    }),
                ))
            }
            InventoryCommand::Transfer { lot_id, to, reason } => self.transfer(lot_id, to, reason),
            InventoryCommand::Return {
                lot_id,
                quantity,
                reason,
            } => {
                inv.lot(lot_id)
                    .ok_or_else(|| MaterialError::UnknownLot(lot_id.clone()))?;
                let reason =
                    required(reason, "el motivo").map_err(|_| MaterialError::MissingReason)?;
                let quantity = positive(*quantity)?;
                self.keeps_reserved(lot_id, -quantity)?;
                self.record(Entry {
                    kind: MovementKind::Return,
                    lot: lot_id,
                    quantity,
                    batch: None,
                    stage: None,
                    reason: &reason,
                });
                self.check_reorder(lot_id);
                Ok((
                    lot_id.clone(),
                    EventKind::Material(MaterialEvent::Returned { quantity, reason }),
                ))
            }
        }
    }

    /// Lo que queda tras `delta` no puede bajar de cero ni de lo reservado.
    fn keeps_reserved(&self, lot: &ElementId, delta: f64) -> Result<(), MaterialError> {
        let inv = &self.project.inventory;
        let left = inv.on_hand(lot) + delta;
        if left < -1e-9 || left + 1e-9 < inv.reserved(lot, None) {
            return Err(MaterialError::WouldGoNegative {
                lot: lot.clone(),
                left,
            });
        }
        Ok(())
    }

    /// Avisa si el material del lote quedó bajo su punto de reorden.
    pub(super) fn check_reorder(&mut self, lot: &ElementId) {
        let inv = &self.project.inventory;
        let Some(m) = inv.lot(lot).and_then(|l| inv.material(&l.material_id)) else {
            return;
        };
        let available = inv.available_of(&m.id);
        if available < m.reorder_point {
            let kind = MaterialEvent::BelowReorder {
                material: m.name.clone(),
                available,
            };
            let source = m.id.clone();
            self.emit(
                source,
                crate::event::Severity::Warning,
                EventKind::Material(kind),
            );
        }
    }
}
