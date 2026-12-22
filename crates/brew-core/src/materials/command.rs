//! Órdenes del almacén y sus errores.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::Inspection;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InventoryCommand {
    /// Entrada: genera un lote interno nuevo en cuarentena.
    Receive {
        material_id: ElementId,
        supplier_id: ElementId,
        document: String,
        supplier_lot: String,
        quantity: f64,
        expires: Option<Date>,
        location: String,
        order: Option<String>,
        /// Precio por unidad de la factura; sin él se usa el costo estándar del material.
        #[serde(default)]
        unit_cost: Option<f64>,
    },
    Inspect {
        lot_id: ElementId,
        result: Inspection,
        notes: String,
    },
    /// Corrección o merma: la cantidad lleva signo y el motivo es obligatorio.
    Adjust {
        lot_id: ElementId,
        delta: f64,
        reason: String,
    },
    /// Traspaso del lote entero a otra ubicación (id, código o nombre).
    Transfer {
        lot_id: ElementId,
        to: String,
        reason: String,
    },
    /// Devolución al proveedor de lo que no está apartado.
    Return {
        lot_id: ElementId,
        quantity: f64,
        reason: String,
    },
}

impl InventoryCommand {
    pub fn subject(&self) -> Option<&ElementId> {
        match self {
            Self::Receive { .. } => None,
            Self::Inspect { lot_id, .. }
            | Self::Adjust { lot_id, .. }
            | Self::Return { lot_id, .. }
            | Self::Transfer { lot_id, .. } => Some(lot_id),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum MaterialError {
    #[error("ubicación inexistente: {0}")]
    UnknownLocation(String),
    #[error("{0}")]
    Rule(String),
    #[error("material inexistente: {0}")]
    UnknownMaterial(ElementId),
    #[error("proveedor inexistente: {0}")]
    UnknownSupplier(ElementId),
    #[error("lote inexistente: {0}")]
    UnknownLot(ElementId),
    #[error("la cantidad debe ser mayor que 0")]
    InvalidQuantity,
    #[error("falta {0}")]
    Missing(&'static str),
    #[error("el motivo es obligatorio")]
    MissingReason,
    #[error("{0} ya fue inspeccionado")]
    AlreadyInspected(ElementId),
    #[error("{lot}: quedarían {left:.3}, menos que lo reservado o que cero")]
    WouldGoNegative { lot: ElementId, left: f64 },
    #[error(
        "falta {material}: se necesitan {needed:.3} y hay {available:.3} aprobado y sin caducar"
    )]
    Shortage {
        material: ElementId,
        needed: f64,
        available: f64,
    },
}
