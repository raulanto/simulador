//! Trazabilidad en los dos sentidos a partir de los consumos.

use super::{Inventory, MovementKind};
use crate::id::ElementId;

/// Un lote de proveedor usado en un lote de cerveza.
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub batch_id: ElementId,
    pub lot_id: ElementId,
    pub material_id: ElementId,
    pub supplier_id: ElementId,
    pub supplier_lot: String,
    pub quantity: f64,
}

impl Inventory {
    fn traces(&self) -> impl Iterator<Item = Trace> + '_ {
        self.movements()
            .iter()
            .filter(|m| m.kind == MovementKind::Consumption)
            .filter_map(|m| {
                let lot = self.lot(&m.lot_id)?;
                Some(Trace {
                    batch_id: m.batch_id.clone()?,
                    lot_id: lot.id.clone(),
                    material_id: lot.material_id.clone(),
                    supplier_id: lot.supplier_id.clone(),
                    supplier_lot: lot.supplier_lot.clone(),
                    quantity: m.quantity,
                })
            })
    }

    /// Hacia atrás: qué lotes de proveedor lleva un lote de cerveza (sumados por lote interno).
    pub fn trace_back(&self, batch: &ElementId) -> Vec<Trace> {
        let mut out: Vec<Trace> = Vec::new();
        for t in self.traces().filter(|t| &t.batch_id == batch) {
            match out.iter_mut().find(|o| o.lot_id == t.lot_id) {
                Some(o) => o.quantity += t.quantity,
                None => out.push(t),
            }
        }
        out
    }

    /// Lotes de producto terminado que salieron de un lote de producción.
    pub fn produced_from(&self, batch: &ElementId) -> Vec<&super::Lot> {
        self.lots
            .iter()
            .filter(|l| l.batch_id.as_ref() == Some(batch))
            .collect()
    }

    /// Hacia adelante: en qué lotes de cerveza se usó un lote del proveedor, por su código
    /// de proveedor o por el lote interno.
    pub fn trace_forward(&self, lot: &str) -> Vec<Trace> {
        let mut out: Vec<Trace> = Vec::new();
        for t in self
            .traces()
            .filter(|t| t.supplier_lot == lot || t.lot_id.0 == lot)
        {
            match out
                .iter_mut()
                .find(|o| o.batch_id == t.batch_id && o.lot_id == t.lot_id)
            {
                Some(o) => o.quantity += t.quantity,
                None => out.push(t),
            }
        }
        out
    }
}
