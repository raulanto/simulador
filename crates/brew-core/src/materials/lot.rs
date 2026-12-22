//! Lote interno: lo que entró en una recepción, con su lote de proveedor y su inspección.

use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::event::UserId;
use crate::id::ElementId;

/// Resultado de la inspección. Solo lo aprobado se puede reservar y consumir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Inspection {
    Approved,
    Quarantine,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LotStatus {
    /// Recién recibido, sin inspeccionar: queda en cuarentena.
    #[default]
    Quarantine,
    Approved,
    Rejected,
}

impl LotStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Quarantine => "En cuarentena",
            Self::Approved => "Aprobado",
            Self::Rejected => "Rechazado",
        }
    }
}

impl From<Inspection> for LotStatus {
    fn from(i: Inspection) -> Self {
        match i {
            Inspection::Approved => Self::Approved,
            Inspection::Quarantine => Self::Quarantine,
            Inspection::Rejected => Self::Rejected,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lot {
    /// Lote interno único (L-0001…).
    pub id: ElementId,
    pub material_id: ElementId,
    pub supplier_id: ElementId,
    /// Lote que trae el proveedor en su etiqueta.
    pub supplier_lot: String,
    /// Factura o remisión.
    pub document: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    pub expires: Option<Date>,
    pub location: String,
    pub status: LotStatus,
    #[serde(default)]
    pub notes: String,
    pub received_by: UserId,
    pub received_at: Timestamp,
    /// Precio por unidad del material según la factura (esquema 22, ADR 0011); valoriza
    /// lo que se consume de este lote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_cost: Option<f64>,
    /// Lote de producción del que salió un lote de producto terminado (esquema 24, ADR 0013).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch_id: Option<ElementId>,
}
