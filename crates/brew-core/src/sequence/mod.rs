//! Secuencias: un grafo de pasos con acciones, condición de avance, tiempo máximo y qué hacer
//! si fallan. Cada paso sale por «Sí» (`next`) y, si es una decisión o falla con `Goto`, por
//! «No» (`fail_to`). Una lista sin enlaces explícitos se recorre en orden.

mod check;
mod graph;
mod run;

pub use graph::ROW;
pub use run::{RunStatus, SequenceRun};

use serde::{Deserialize, Serialize};

use crate::condition::Condition;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sequence {
    pub id: ElementId,
    pub name: String,
    pub steps: Vec<Step>,
    /// Paso por el que empieza; sin él, el primero de la lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<ElementId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// Id del nodo dentro de la secuencia; lo usan los enlaces.
    #[serde(default)]
    pub id: ElementId,
    #[serde(default)]
    pub kind: StepKind,
    pub label: String,
    /// Se aplican al entrar al paso, en orden.
    pub actions: Vec<StepAction>,
    /// Todas deben cumplirse para pasar al siguiente (en una decisión, para salir por «Sí»).
    pub advance: Vec<Condition>,
    /// Tiempo máximo del paso en s; 0 = sin límite.
    pub timeout_s: f64,
    pub on_fail: OnFail,
    /// Reintentos con `OnFail::Retry` antes de detener.
    #[serde(default)]
    pub retries: u32,
    #[serde(default)]
    pub next: Next,
    /// Rama «No» de una decisión o destino de `OnFail::Goto`; sin él, fin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fail_to: Option<ElementId>,
    /// Posición del nodo en el diagrama, en px de diagrama; sin ella se acomoda en columna.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<DiagramPoint>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DiagramPoint {
    pub x: f64,
    pub y: f64,
}

/// Qué es el nodo; cambia cómo se ejecuta y cómo se dibuja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StepKind {
    /// Acciona equipos y espera su condición.
    #[default]
    Action,
    /// Solo espera la condición (sensor, tiempo).
    Wait,
    /// Evalúa la condición una vez: «Sí» → `next`, «No» → `fail_to`.
    Decision,
    /// Espera a que alguien con «Autorizar equipo crítico» continúe.
    Authorization,
}

impl StepKind {
    pub const ALL: [StepKind; 4] = [
        Self::Action,
        Self::Wait,
        Self::Decision,
        Self::Authorization,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Action => "Paso",
            Self::Wait => "Espera",
            Self::Decision => "Decisión",
            Self::Authorization => "Autorización",
        }
    }
}

/// A dónde sigue un paso que se cumplió.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum Next {
    /// El siguiente de la lista (secuencias lineales).
    #[default]
    Following,
    To(ElementId),
    End,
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
    /// Sigue por «Sí» como si se hubiera cumplido.
    Skip,
    /// Espera a que el operador continúe o aborte.
    AskOperator,
    /// Repite el paso hasta `retries` veces; después detiene.
    Retry,
    /// Sale por «No» (`fail_to`).
    Goto,
}

impl OnFail {
    pub const ALL: [OnFail; 5] = [
        Self::Stop,
        Self::Skip,
        Self::Retry,
        Self::AskOperator,
        Self::Goto,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Stop => "detener",
            Self::Skip => "saltar",
            Self::AskOperator => "pedir intervención",
            Self::Retry => "reintentar",
            Self::Goto => "ir a la rama «No»",
        }
    }
}

impl Step {
    /// Un paso vacío de `kind`, sin tiempo máximo y que se detiene si falla.
    pub fn new(id: impl Into<String>, kind: StepKind, label: impl Into<String>) -> Self {
        Self {
            id: ElementId::new(id),
            kind,
            label: label.into(),
            actions: Vec::new(),
            advance: Vec::new(),
            timeout_s: 0.0,
            on_fail: OnFail::Stop,
            retries: 0,
            next: Next::Following,
            fail_to: None,
            at: None,
            note: String::new(),
        }
    }

    /// Si dibuja la salida «No».
    pub fn has_no_branch(&self) -> bool {
        self.kind == StepKind::Decision || self.on_fail == OnFail::Goto
    }
}
