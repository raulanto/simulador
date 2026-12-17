//! Eventos: todo cambio de estado deja uno.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::connection::PortRef;
use crate::equipment::EquipmentState;
use crate::id::ElementId;
use crate::units::{PositionMm, SizeMm};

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
    EquipmentAdded {
        tag: String,
    },
    EquipmentRemoved {
        tag: String,
    },
    EquipmentMoved {
        from: PositionMm,
        to: PositionMm,
    },
    EquipmentResized {
        from: SizeMm,
        to: SizeMm,
    },
    Connected {
        from: PortRef,
        to: PortRef,
    },
    Disconnected {
        from: PortRef,
        to: PortRef,
    },
    /// Un cambio del plano revertido con Deshacer; lleva el evento del cambio aplicado.
    Undone(Box<EventKind>),
    Redone(Box<EventKind>),
}

impl EventKind {
    /// Texto para la bitácora, en español.
    pub fn describe(&self, source: &ElementId) -> String {
        let end = |p: &PortRef| format!("{}.{}", p.element_id, p.port_id);
        match self {
            Self::ProjectLoaded { name } => format!("Proyecto «{name}» cargado"),
            Self::EquipmentStateChanged { from, to } => {
                format!("{source}: {} → {}", from.label(), to.label())
            }
            Self::CommandRejected { reason } => format!("Comando rechazado: {reason}"),
            Self::EquipmentAdded { tag } => format!("{tag} agregado al plano"),
            Self::EquipmentRemoved { tag } => format!("{tag} quitado del plano"),
            Self::EquipmentMoved { to, .. } => {
                format!("{source} movido a ({:.0}, {:.0}) mm", to.x, to.y)
            }
            Self::EquipmentResized { to, .. } => {
                format!("{source} ahora mide {:.0} × {:.0} mm", to.width, to.height)
            }
            Self::Connected { from, to } => format!("Conexión {} → {}", end(from), end(to)),
            Self::Disconnected { from, to } => {
                format!("Desconexión {} → {}", end(from), end(to))
            }
            Self::Undone(inner) => format!("Deshecho: {}", inner.describe(source)),
            Self::Redone(inner) => format!("Rehecho: {}", inner.describe(source)),
        }
    }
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
        self.kind.describe(&self.source_id)
    }
}
