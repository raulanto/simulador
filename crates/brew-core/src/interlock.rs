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
    /// Qué hacer si un sensor del que depende no es confiable (NAMUR NE 107 F o C).
    #[serde(default)]
    pub on_bad_signal: BadSignal,
}

/// Ruta segura ante una lectura no confiable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BadSignal {
    /// Se trata como incumplido: el equipo no enciende o se bloquea. Es lo seguro.
    #[default]
    Trip,
    /// Se ignora la condición de ese sensor (puenteo consciente, queda en la bitácora del
    /// interbloqueo al dispararse otra cosa).
    Ignore,
}

impl BadSignal {
    pub fn label(self) -> &'static str {
        match self {
            Self::Trip => "Disparar (ruta segura)",
            Self::Ignore => "Ignorar la condición",
        }
    }
}
