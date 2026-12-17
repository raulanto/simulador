//! El proyecto de proceso: equipos, sensores, tuberías, interbloqueos, etapas y secuencias.

mod validate;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::connection::Connection;
use crate::equipment::Equipment;
use crate::id::ElementId;
use crate::interlock::Interlock;
use crate::sensor::Sensor;
use crate::sequence::Sequence;
use crate::stage::StageRule;

/// Versión del esquema que entiende este código.
pub const SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Mode {
    /// Los valores salen del motor de simulación.
    #[default]
    Test,
    /// Los valores saldrían de un driver de hardware (fase 1: no hay).
    Real,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Test => "prueba",
            Self::Real => "real",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub schema: u32,
    pub name: String,
    pub mode: Mode,
    pub equipment: Vec<Equipment>,
    pub sensors: Vec<Sensor>,
    pub connections: Vec<Connection>,
    pub interlocks: Vec<Interlock>,
    pub stages: Vec<StageRule>,
    pub sequences: Vec<Sequence>,
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            name: name.into(),
            mode: Mode::Test,
            equipment: Vec::new(),
            sensors: Vec::new(),
            connections: Vec::new(),
            interlocks: Vec::new(),
            stages: Vec::new(),
            sequences: Vec::new(),
        }
    }

    pub fn equipment(&self, id: &ElementId) -> Option<&Equipment> {
        self.equipment.iter().find(|e| &e.id == id)
    }

    pub fn equipment_mut(&mut self, id: &ElementId) -> Option<&mut Equipment> {
        self.equipment.iter_mut().find(|e| &e.id == id)
    }

    pub fn sensor(&self, id: &ElementId) -> Option<&Sensor> {
        self.sensors.iter().find(|s| &s.id == id)
    }

    pub fn sequence(&self, id: &ElementId) -> Option<&Sequence> {
        self.sequences.iter().find(|s| &s.id == id)
    }
}
