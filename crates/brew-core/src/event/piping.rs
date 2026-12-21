//! Eventos de las tuberías: especificación, clases, partir una línea, problemas introducidos y
//! lo que observa el motor (cavitación, golpe de ariete, merma, ruptura, congelamiento).

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PipingEvent {
    SpecChanged {
        designation: String,
    },
    ClassSaved {
        code: String,
    },
    ClassRemoved {
        code: String,
    },
    FaultSet {
        label: String,
        start_s: f64,
    },
    FaultCleared,
    Cavitation {
        npsh_a_m: f64,
        npsh_r_m: f64,
    },
    WaterHammer {
        surge_bar: f64,
        pn_bar: f64,
    },
    /// Merma acumulada por una fuga o una ruptura, L.
    Loss {
        litres: f64,
    },
    Rupture,
    Frozen {
        temp_c: f64,
    },
    Velocity {
        v: f64,
        lo: f64,
        hi: f64,
    },
}

impl PipingEvent {
    pub fn describe(&self, source: &ElementId) -> String {
        match self {
            Self::SpecChanged { designation } => format!("{source}: línea {designation} guardada"),
            Self::ClassSaved { code } => format!("Clase de tubería {code} guardada"),
            Self::ClassRemoved { code } => format!("Clase de tubería {code} borrada"),
            Self::FaultSet { label, start_s } => {
                format!("{source}: problema programado, {label}, desde t = {start_s:.0} s")
            }
            Self::FaultCleared => format!("{source}: problema de la línea restablecido"),
            Self::Cavitation { npsh_a_m, npsh_r_m } => format!(
                "{source}: cavitación, NPSH disponible {npsh_a_m:.1} m < requerido {npsh_r_m:.1} m"
            ),
            Self::WaterHammer { surge_bar, pn_bar } if surge_bar > pn_bar => {
                format!("{source}: golpe de ariete de {surge_bar:.1} bar, supera la PN {pn_bar:.0}")
            }
            Self::WaterHammer { surge_bar, .. } => {
                format!("{source}: golpe de ariete de {surge_bar:.1} bar")
            }
            Self::Loss { litres } => format!("{source}: merma por fuga, {litres:.1} L"),
            Self::Rupture => {
                format!("{source}: ruptura de la línea; se sugiere paro de emergencia")
            }
            Self::Frozen { temp_c } => {
                format!("{source}: línea congelada a {temp_c:.1} °C, sin paso")
            }
            Self::Velocity { v, lo, hi } => {
                format!("{source}: {v:.2} m/s, fuera de lo recomendado ({lo}–{hi} m/s)")
            }
        }
    }
}
