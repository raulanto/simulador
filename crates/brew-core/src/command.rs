//! Comandos del usuario. La interfaz solo los construye; `Plant` los valida.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::connection::PortRef;
use crate::equipment::EquipmentKind;
use crate::id::ElementId;
use crate::units::{PositionMm, SizeMm};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Command {
    TurnOn {
        equipment_id: ElementId,
    },
    TurnOff {
        equipment_id: ElementId,
    },
    /// Cambio del plano; se puede deshacer.
    Edit(EditCommand),
    Undo,
    Redo,
}

/// Edición del plano. Posiciones y tamaños en mm; se ajustan a la cuadrícula.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EditCommand {
    AddEquipment {
        kind: EquipmentKind,
        position: PositionMm,
    },
    RemoveEquipment {
        equipment_id: ElementId,
    },
    MoveEquipment {
        equipment_id: ElementId,
        to: PositionMm,
    },
    ResizeEquipment {
        equipment_id: ElementId,
        size: SizeMm,
    },
    Connect {
        from: PortRef,
        to: PortRef,
    },
    Disconnect {
        connection_id: ElementId,
    },
}

impl Command {
    /// Elemento al que va dirigido, para la bitácora de un rechazo.
    pub fn subject(&self) -> Option<&ElementId> {
        match self {
            Self::TurnOn { equipment_id } | Self::TurnOff { equipment_id } => Some(equipment_id),
            Self::Edit(edit) => edit.subject(),
            Self::Undo | Self::Redo => None,
        }
    }
}

impl EditCommand {
    pub fn subject(&self) -> Option<&ElementId> {
        match self {
            Self::RemoveEquipment { equipment_id }
            | Self::MoveEquipment { equipment_id, .. }
            | Self::ResizeEquipment { equipment_id, .. } => Some(equipment_id),
            Self::Connect { from, .. } => Some(&from.element_id),
            Self::Disconnect { connection_id } => Some(connection_id),
            Self::AddEquipment { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum CommandError {
    #[error("equipo inexistente: {0}")]
    UnknownEquipment(ElementId),
    #[error("{id} no puede pasar de «{from}» a «{to}»")]
    InvalidTransition {
        id: ElementId,
        from: &'static str,
        to: &'static str,
    },
    #[error("{0} está encendido: apágalo antes de quitarlo")]
    EquipmentRunning(ElementId),
    #[error("conexión inexistente: {0}")]
    UnknownConnection(ElementId),
    #[error("puerto inexistente: {0}.{1}")]
    UnknownPort(ElementId, String),
    #[error("solo se une una salida con una entrada del mismo tipo, en equipos distintos")]
    IncompatiblePorts,
    #[error("la entrada {0}.{1} ya tiene una conexión")]
    InputTaken(ElementId, String),
    #[error("no hay nada que deshacer")]
    NothingToUndo,
    #[error("no hay nada que rehacer")]
    NothingToRedo,
}
