//! Lo que el motor observa en las líneas en un paso y la planta convierte en eventos.

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq)]
pub enum Observation {
    /// En la bomba `source`.
    Cavitation {
        npsh_a_m: f64,
        npsh_r_m: f64,
    },
    WaterHammer {
        surge_bar: f64,
        pn_bar: f64,
    },
    /// Lo que se perdió en este paso, L.
    Lost {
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

impl Observation {
    /// Clave para avisar una sola vez mientras dura.
    pub fn key(&self) -> u8 {
        match self {
            Self::Cavitation { .. } => 0,
            Self::WaterHammer { .. } => 1,
            Self::Lost { .. } => 2,
            Self::Rupture => 3,
            Self::Frozen { .. } => 4,
            Self::Velocity { .. } => 5,
        }
    }
}

/// Una observación sobre una línea o una bomba (`source`).
#[derive(Debug, Clone, PartialEq)]
pub struct PipeObservation {
    pub source: ElementId,
    pub what: Observation,
}
