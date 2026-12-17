//! Eventos: todo cambio de estado deja uno.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::equipment::EquipmentState;
use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "Información",
            Self::Warning => "Advertencia",
            Self::Critical => "Crítica",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(pub String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    ProjectLoaded {
        name: String,
    },
    EquipmentStateChanged {
        from: EquipmentState,
        to: EquipmentState,
    },
    CommandRejected {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Orden de emisión, único dentro de la bitácora.
    pub seq: u64,
    pub source_id: ElementId,
    pub user_id: Option<UserId>,
    /// Tiempo de simulación en s.
    pub sim_time_s: f64,
    /// Hora de reloj, la pone quien llama (el motor no lee el reloj).
    pub wall_time: Timestamp,
    pub severity: Severity,
    pub kind: EventKind,
}

impl Event {
    /// Texto para la bitácora, en español.
    pub fn message(&self) -> String {
        match &self.kind {
            EventKind::ProjectLoaded { name } => format!("Proyecto «{name}» cargado"),
            EventKind::EquipmentStateChanged { from, to } => {
                format!("{}: {} → {}", self.source_id, from.label(), to.label())
            }
            EventKind::CommandRejected { reason } => format!("Comando rechazado: {reason}"),
        }
    }
}
