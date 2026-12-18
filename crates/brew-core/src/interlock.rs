//! Interbloqueos: condiciones que un equipo necesita para encender y para seguir encendido.

use serde::{Deserialize, Serialize};

use crate::condition::Condition;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interlock {
    pub equipment_id: ElementId,
    /// Qué protege, en palabras, por ejemplo «nivel mínimo del 20 % antes de calentar».
    pub description: String,
    pub conditions: Vec<Condition>,
}
