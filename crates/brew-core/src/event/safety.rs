//! Eventos de reglas de seguridad e instrumentos: alarmas, interbloqueos y calibraciones.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SafetyEvent {
    AlarmsChanged {
        tag: String,
        count: usize,
    },
    InterlockSaved {
        description: String,
    },
    InterlockRemoved {
        description: String,
    },
    /// Disparó un interbloqueo que solo avisa.
    InterlockWarned {
        reason: String,
    },
    InterlockLatched {
        reason: String,
    },
    InterlockReset,
    BypassStarted {
        reason: String,
        duration_s: f64,
    },
    BypassEnded {
        expired: bool,
    },
    /// Calibración: offset y ganancia antes y después.
    SensorCalibrated {
        tag: String,
        from: (f64, f64),
        to: (f64, f64),
    },
}

impl SafetyEvent {
    pub fn describe(&self, source: &ElementId) -> String {
        match self {
            Self::AlarmsChanged { tag, count } => {
                format!("{tag}: alarmas guardadas ({count})")
            }
            Self::InterlockSaved { description } => {
                format!("{source}: interbloqueo «{description}» guardado")
            }
            Self::InterlockRemoved { description } => {
                format!("{source}: interbloqueo «{description}» borrado")
            }
            Self::InterlockWarned { reason } => {
                format!("{source}: aviso de interbloqueo ({reason})")
            }
            Self::InterlockLatched { reason } => {
                format!("{source}: interbloqueo enclavado, requiere rearme ({reason})")
            }
            Self::InterlockReset => format!("{source}: interbloqueo rearmado"),
            Self::BypassStarted { reason, duration_s } => format!(
                "{source}: interbloqueo en bypass por {:.0} min ({reason})",
                duration_s / 60.0
            ),
            Self::BypassEnded { expired: true } => format!("{source}: terminó el bypass (venció)"),
            Self::BypassEnded { expired: false } => format!("{source}: bypass retirado"),
            Self::SensorCalibrated { tag, from, to } => format!(
                "{tag}: calibrado, offset {} → {} y ganancia {} → {}",
                from.0, to.0, from.1, to.1
            ),
        }
    }
}
