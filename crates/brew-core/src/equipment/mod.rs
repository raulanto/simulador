//! Equipos de la planta.

mod kind;
mod state;

pub use kind::EquipmentKind;
pub use state::EquipmentState;

use serde::{Deserialize, Serialize};

use crate::connection::Port;
use crate::id::ElementId;
use crate::units::{PositionMm, SizeMm};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    pub id: ElementId,
    /// Etiqueta de planta, por ejemplo `TK-101`.
    pub tag: String,
    pub kind: EquipmentKind,
    pub position: PositionMm,
    pub size: SizeMm,
    #[serde(default)]
    pub state: EquipmentState,
    /// Potencia nominal en W, si aplica.
    #[serde(default)]
    pub power_w: Option<f64>,
    #[serde(default)]
    pub ports: Vec<Port>,
    /// Recipiente donde va montado (resistencias, extractores, difusores).
    #[serde(default)]
    pub mounted_on: Option<ElementId>,
}
