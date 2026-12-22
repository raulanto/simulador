//! Acciones de la pestaña «Inventario y compras» (ADR 0014): pedido a mano con
//! `Command::Supply`; la configuración se edita con `doc_edit::<Supply>`.

use brew_core::supply::SupplyCommand;
use brew_core::{Command, ElementId};

use super::PlantWindow;

impl PlantWindow {
    pub fn supply_order(&mut self, material_id: ElementId) {
        self.run(Command::Supply(SupplyCommand::Order {
            material_id,
            quantity: None,
        }));
    }
}
