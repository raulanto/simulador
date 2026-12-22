//! Equipos de la planta.

pub mod anchor;
mod class;
mod kind;
mod state;

pub use class::{ClassGroup, EquipmentClass};
pub use kind::EquipmentKind;
pub use state::EquipmentState;

use serde::{Deserialize, Serialize};

use crate::connection::Port;
use crate::id::ElementId;
use crate::style::{Constraints, Style};
use crate::units::{PositionMm, SizeMm};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    pub id: ElementId,
    /// Etiqueta de planta, por ejemplo `TK-101`.
    pub tag: String,
    /// Modelo de simulación (la física que usa el motor).
    pub kind: EquipmentKind,
    /// Tipo del catálogo del proyecto del que salió; sin él, el tipo base de su modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<ElementId>,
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
    /// Aspecto en el plano.
    #[serde(default)]
    pub style: Style,
    /// Cómo sigue a su recipiente (`mounted_on`) al moverlo o cambiarlo de tamaño. Sin
    /// restricciones se queda donde está.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraints: Option<Constraints>,
    /// Solo arranca con la autorización de alguien que tenga ese permiso.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub requires_authorization: bool,
}
