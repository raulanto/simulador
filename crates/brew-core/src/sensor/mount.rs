//! Dónde va un sensor además de su equipo: en una tubería, y su último registro de
//! calibración.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::event::UserId;
use crate::id::ElementId;

/// Montado en una tubería (conexión), a `at_pct` de su largo desde el origen (0–100 %).
/// El `equipment_id` del sensor es entonces el equipo aguas arriba, que da el número del tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipeMount {
    pub connection_id: ElementId,
    #[serde(default = "half")]
    pub at_pct: f64,
}

fn half() -> f64 {
    50.0
}

/// Última calibración: cuándo, quién y offset y ganancia antes y después.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    pub at: Timestamp,
    pub by: Option<UserId>,
    pub from: (f64, f64),
    pub to: (f64, f64),
}
