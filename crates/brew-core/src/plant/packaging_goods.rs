//! Cierre de la línea de envasado: la cerveza que salió del tanque y el lote de producto
//! terminado (ADR 0013).

use super::Plant;
use super::inventory::Entry;
use crate::event::{EventKind, MaterialEvent, PackagingEvent as Ev, Severity};
use crate::id::ElementId;
use crate::materials::{Lot, LotStatus, MovementKind};
use crate::stage::Stage;

/// Quien entrega el producto terminado.
pub const OWN_SUPPLIER: &str = "planta";

impl Plant {
    /// Avisa al motor lo que salió del tanque cuando pasa de `at_least` litros.
    pub(super) fn draw(&mut self, at_least: f64) {
        let l = self.pack.undrawn_l;
        if l > at_least.max(1e-9) {
            self.pack.undrawn_l = 0.0;
            let src = self
                .project
                .packaging
                .source_id
                .clone()
                .unwrap_or_else(|| ElementId::new("envasado"));
            self.emit(
                src,
                Severity::Info,
                EventKind::Packaging(Ev::Drawn { liters: l }),
            );
        }
    }

    /// Da de alta las botellas buenas como un lote de producto terminado del lote de cerveza.
    pub(super) fn finished_goods(&mut self, batch_id: &ElementId, code: &str) -> Option<ElementId> {
        let k = &self.project.packaging;
        let product = k.product_id.clone()?;
        let bottles = self.pack.bottles;
        if bottles == 0 {
            return None;
        }
        let place = if k.location.trim().is_empty() {
            "Producto terminado".to_string()
        } else {
            k.location.clone()
        };
        let id = self.next_lot_code(&product, &place);
        self.project.inventory.lots.push(Lot {
            id: id.clone(),
            material_id: product.clone(),
            supplier_id: ElementId::new(OWN_SUPPLIER),
            supplier_lot: code.to_string(),
            document: format!("Envasado {code}"),
            order: None,
            expires: None,
            location: place,
            status: LotStatus::Approved,
            notes: String::new(),
            received_by: self.user_or_plant(),
            received_at: self.wall_time,
            unit_cost: None,
            batch_id: Some(batch_id.clone()),
        });
        self.record(Entry {
            kind: MovementKind::Receipt,
            lot: &id,
            quantity: bottles as f64,
            batch: Some(batch_id),
            stage: Some(Stage::E8ReadyForPackaging),
            reason: "Producto terminado",
        });
        let unit = self
            .project
            .inventory
            .material(&product)
            .map_or("pza".to_string(), |m| m.unit.symbol().to_string());
        let name = self
            .project
            .inventory
            .material(&product)
            .map_or(product.0.clone(), |m| m.name.clone());
        let kind = MaterialEvent::Received {
            material: name,
            quantity: bottles as f64,
            unit,
            supplier_lot: code.to_string(),
            approved: true,
        };
        self.emit(id.clone(), Severity::Info, EventKind::Material(kind));
        Some(id)
    }
}
