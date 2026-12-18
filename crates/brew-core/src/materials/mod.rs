//! Materiales (README §4): catálogo, proveedores, lotes internos y movimientos inmutables.
//! Las existencias se calculan siempre a partir de los movimientos; una corrección es un
//! ajuste nuevo con motivo, nunca una edición.

mod command;
mod lot;
mod movement;
mod stock;
mod trace;
mod warnings;

#[cfg(test)]
mod tests;

pub use command::{InventoryCommand, MaterialError};
pub use lot::{Inspection, Lot, LotStatus};
pub use movement::{Movement, MovementKind};
pub use stock::Pick;
pub use trace::Trace;
pub use warnings::{StockWarning, WarningKind};

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialKind {
    Malt,
    Hops,
    Yeast,
    Water,
    Co2,
    Sanitizer,
    /// Envases: se registran desde ya para el envasado de la fase 2.
    Bottle,
    Cap,
    Label,
}

impl MaterialKind {
    pub const ALL: [MaterialKind; 9] = [
        Self::Malt,
        Self::Hops,
        Self::Yeast,
        Self::Water,
        Self::Co2,
        Self::Sanitizer,
        Self::Bottle,
        Self::Cap,
        Self::Label,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Malt => "Malta",
            Self::Hops => "Lúpulo",
            Self::Yeast => "Levadura",
            Self::Water => "Agua",
            Self::Co2 => "CO₂",
            Self::Sanitizer => "Sanitizante",
            Self::Bottle => "Botella",
            Self::Cap => "Tapa",
            Self::Label => "Etiqueta",
        }
    }
}

/// Unidades del inventario: masa en kg, volumen en L o piezas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialUnit {
    Kilogram,
    Liter,
    Piece,
}

impl MaterialUnit {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Kilogram => "kg",
            Self::Liter => "L",
            Self::Piece => "u",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub id: ElementId,
    pub code: String,
    pub name: String,
    pub kind: MaterialKind,
    pub unit: MaterialUnit,
    /// Bajo esta cantidad disponible se avisa para reordenar.
    pub reorder_point: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<ElementId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Supplier {
    pub id: ElementId,
    pub name: String,
}

/// Todo lo del almacén. Vive en el proyecto, que se guarda completo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inventory {
    pub suppliers: Vec<Supplier>,
    pub materials: Vec<Material>,
    pub lots: Vec<Lot>,
    /// Solo crece: no hay forma de editar ni borrar un movimiento.
    movements: Vec<Movement>,
}

impl Inventory {
    pub fn material(&self, id: &ElementId) -> Option<&Material> {
        self.materials.iter().find(|m| &m.id == id)
    }

    pub fn supplier(&self, id: &ElementId) -> Option<&Supplier> {
        self.suppliers.iter().find(|s| &s.id == id)
    }

    pub fn lot(&self, id: &ElementId) -> Option<&Lot> {
        self.lots.iter().find(|l| &l.id == id)
    }

    pub fn movements(&self) -> &[Movement] {
        &self.movements
    }

    pub(crate) fn record(&mut self, m: Movement) -> &Movement {
        self.movements.push(m);
        &self.movements[self.movements.len() - 1]
    }

    /// Código del siguiente lote interno: L-0001, L-0002…
    pub(crate) fn next_lot_id(&self) -> ElementId {
        ElementId::new(format!("L-{:04}", self.lots.len() + 1))
    }
}
