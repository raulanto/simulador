//! Eventos de manufactura: fallas y reparaciones, mantenimiento, turnos y la configuración.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ManufacturingEvent {
    /// Configuración de fallas, mantenimiento y turnos guardada.
    Saved,
    /// Falló tras `age` en la unidad `unit` (h o ciclos).
    Failed {
        age: f64,
        unit: String,
    },
    RepairStarted,
    Repaired {
        hours: f64,
    },
    MaintenanceDue {
        plan: String,
    },
    MaintenanceStarted {
        plan: String,
    },
    MaintenanceDone {
        plan: String,
        hours: f64,
    },
    ShiftEnded,
    ShiftStarted,
    /// Empieza o termina un paro con causa (cambio de formato, hambruna, bloqueo, sin operador).
    Stopped {
        cause: String,
    },
    Resumed {
        cause: String,
    },
}

impl ManufacturingEvent {
    pub fn describe(&self, source: &ElementId) -> String {
        match self {
            Self::Saved => "Fallas, mantenimiento y turnos guardados".into(),
            Self::Failed { age, unit } => format!("{source}: falla tras {age:.1} {unit}"),
            Self::RepairStarted => format!("{source}: empieza la reparación"),
            Self::Repaired { hours } => {
                format!("{source}: reparado, {hours:.2} h fuera de servicio")
            }
            Self::MaintenanceDue { plan } => format!("{source}: toca «{plan}»"),
            Self::MaintenanceStarted { plan } => format!("{source}: empieza «{plan}»"),
            Self::MaintenanceDone { plan, hours } => {
                format!("{source}: «{plan}» terminado en {hours:.2} h")
            }
            Self::ShiftEnded => format!("{source}: fuera de turno"),
            Self::ShiftStarted => format!("{source}: empieza el turno"),
            Self::Stopped { cause } => format!("{source}: paro por {cause}"),
            Self::Resumed { cause } => format!("{source}: termina el paro por {cause}"),
        }
    }

    pub fn is_warning(&self) -> bool {
        matches!(self, Self::Failed { .. })
    }
}
