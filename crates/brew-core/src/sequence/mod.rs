//! Secuencias en cadena: pasos con acciones, condición de avance, tiempo máximo y qué hacer si fallan.

mod run;

pub use run::{RunStatus, SequenceRun};

use serde::{Deserialize, Serialize};

use crate::condition::Condition;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sequence {
    pub id: ElementId,
    pub name: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub label: String,
    /// Se aplican al entrar al paso, en orden.
    pub actions: Vec<StepAction>,
    /// Todas deben cumplirse para pasar al siguiente.
    pub advance: Vec<Condition>,
    /// Tiempo máximo del paso en s; 0 = sin límite.
    pub timeout_s: f64,
    pub on_fail: OnFail,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepAction {
    pub equipment_id: ElementId,
    pub turn_on: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnFail {
    /// Detiene la secuencia y apaga lo que ella encendió.
    Stop,
    /// Sigue con el paso siguiente.
    Skip,
    /// Espera a que el operador continúe o aborte.
    AskOperator,
}

impl OnFail {
    pub fn label(self) -> &'static str {
        match self {
            Self::Stop => "detener",
            Self::Skip => "saltar",
            Self::AskOperator => "pedir intervención",
        }
    }
}
