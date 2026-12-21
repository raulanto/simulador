//! Órdenes de operación de un interbloqueo: rearmar el enclavamiento y puentearlo un tiempo.
//! Crear, cambiar y borrar son ediciones (`EditCommand::{SetInterlock, RemoveInterlock}`).

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

/// Duración máxima de un puenteo, s (un turno).
pub const MAX_BYPASS_S: f64 = 8.0 * 3600.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InterlockCommand {
    Reset {
        interlock_id: ElementId,
    },
    Bypass {
        interlock_id: ElementId,
        reason: String,
        duration_s: f64,
    },
    EndBypass {
        interlock_id: ElementId,
    },
}

impl InterlockCommand {
    pub fn subject(&self) -> &ElementId {
        match self {
            Self::Reset { interlock_id }
            | Self::Bypass { interlock_id, .. }
            | Self::EndBypass { interlock_id } => interlock_id,
        }
    }
}
