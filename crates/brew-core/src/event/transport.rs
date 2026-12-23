//! Eventos de logística y transporte (ADR 0015).

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransportEvent {
    /// Red, flota, bandas y movimientos guardados.
    Saved,
    /// Se pidió un viaje.
    Requested {
        job: u64,
        what: String,
        from: String,
        to: String,
    },
    /// Se entregó; `by` es el vehículo o la banda, `seconds` desde que se pidió.
    Delivered {
        job: u64,
        what: String,
        by: String,
        seconds: f64,
    },
    /// La entrega no pudo hacer lo que seguía (por ejemplo, la ubicación no existe).
    Failed { job: u64, why: String },
    /// Un AGV se fue a cargar.
    Charging { vehicle: String },
}

impl TransportEvent {
    pub fn describe(&self, _source: &ElementId) -> String {
        match self {
            Self::Saved => "Logística y transporte guardado".into(),
            Self::Requested {
                job,
                what,
                from,
                to,
            } => {
                format!("Viaje {job}: {what} de {from} a {to}")
            }
            Self::Delivered {
                job,
                what,
                by,
                seconds,
            } => format!("Viaje {job} entregado por {by}: {what} ({seconds:.0} s)"),
            Self::Failed { job, why } => format!("Viaje {job}: {why}"),
            Self::Charging { vehicle } => format!("{vehicle} va a cargar la batería"),
        }
    }
}
