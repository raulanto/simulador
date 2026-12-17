//! Comandos del usuario. La interfaz solo los construye; `Plant` los valida.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::equipment::EquipmentState;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Command {
    TurnOn { equipment_id: ElementId },
    TurnOff { equipment_id: ElementId },
}

impl Command {
    /// Equipo al que va dirigido y estado que pide.
    pub fn target(&self) -> (&ElementId, EquipmentState) {
        match self {
            Self::TurnOn { equipment_id } => (equipment_id, EquipmentState::On),
            Self::TurnOff { equipment_id } => (equipment_id, EquipmentState::Off),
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
}
