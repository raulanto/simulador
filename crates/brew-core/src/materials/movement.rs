//! Movimiento de material: registro inmutable con usuario, hora, lote interno y lote de
//! producción.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::event::UserId;
use crate::id::ElementId;
use crate::stage::Stage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MovementKind {
    /// Entrada por recepción.
    Receipt,
    /// Apartado para un lote de producción.
    Reservation,
    /// Devuelve lo apartado y no usado.
    Release,
    /// Salida en una etapa; sale de lo reservado.
    Consumption,
    /// Corrección o merma con motivo; la cantidad lleva signo.
    Adjustment,
    /// Devolución al proveedor.
    Return,
    /// Traspaso del lote entero a otra ubicación (`to`); no cambia la existencia.
    Transfer,
}

impl MovementKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Receipt => "Entrada",
            Self::Reservation => "Reserva",
            Self::Release => "Liberación",
            Self::Consumption => "Consumo",
            Self::Adjustment => "Ajuste",
            Self::Return => "Devolución",
            Self::Transfer => "Traspaso",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Movement {
    pub seq: u64,
    pub kind: MovementKind,
    pub lot_id: ElementId,
    /// Positiva, salvo en los ajustes.
    pub quantity: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch_id: Option<ElementId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<Stage>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// Ubicación de destino de un traspaso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<ElementId>,
    pub user: UserId,
    pub wall_time: Timestamp,
    pub sim_time_s: f64,
}
