//! Interbloqueos: condiciones que un equipo necesita para encender y para seguir encendido.
//! Cada uno combina sus condiciones con Y u O, tiene una acción al disparar, una ruta segura
//! ante una lectura no confiable (NE 107), retardo, enclavamiento con rearme manual y puenteo
//! temporal. La evaluación en marcha está en `plant/interlocks.rs`.

mod check;
mod command;

pub use command::{InterlockCommand, MAX_BYPASS_S};

use serde::{Deserialize, Serialize};

use crate::condition::Condition;
use crate::event::UserId;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Interlock {
    /// Único en el proyecto (esquema 11; la migración numera los viejos).
    #[serde(default)]
    pub id: ElementId,
    pub equipment_id: ElementId,
    /// Qué protege, en palabras, por ejemplo «nivel mínimo del 20 % antes de calentar».
    pub description: String,
    pub conditions: Vec<Condition>,
    #[serde(default)]
    pub combine: Combine,
    /// Qué hacer si un sensor del que depende no es confiable (NAMUR NE 107 F o C).
    #[serde(default)]
    pub on_bad_signal: BadSignal,
    #[serde(default)]
    pub action: TripAction,
    /// Tiempo que debe incumplirse antes de disparar, s. No retrasa el permiso de arranque.
    #[serde(default)]
    pub delay_s: f64,
    /// Enclavado: al disparar queda así hasta que alguien lo rearme con todo en orden.
    #[serde(default)]
    pub latch: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bypass: Option<Bypass>,
}

/// Cómo se combinan las condiciones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Combine {
    /// Todas (Y).
    #[default]
    All,
    /// Al menos una (O).
    Any,
}

impl Combine {
    pub const ALL: [Self; 2] = [Self::All, Self::Any];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Todas (Y)",
            Self::Any => "Al menos una (O)",
        }
    }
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
    /// Conserva el último veredicto que dio con lecturas buenas.
    Hold,
}

impl BadSignal {
    pub const ALL: [Self; 3] = [Self::Trip, Self::Ignore, Self::Hold];

    pub fn label(self) -> &'static str {
        match self {
            Self::Trip => "Disparar (ruta segura)",
            Self::Ignore => "Ignorar la condición",
            Self::Hold => "Mantener el último estado",
        }
    }
}

/// Qué hace al disparar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TripAction {
    /// Bloquea el equipo (lo apaga) y no deja encenderlo.
    #[default]
    Block,
    /// Solo avisa con un evento de advertencia.
    Warn,
}

impl TripAction {
    pub const ALL: [Self; 2] = [Self::Block, Self::Warn];

    pub fn label(self) -> &'static str {
        match self {
            Self::Block => "Bloquear el equipo",
            Self::Warn => "Solo avisar",
        }
    }
}

/// Puenteo temporal: mientras dura, el interbloqueo no dispara ni impide arrancar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bypass {
    pub reason: String,
    pub by: Option<UserId>,
    /// Desde y hasta, en tiempo de simulación (s).
    pub from_s: f64,
    pub until_s: f64,
}

/// Estado de un interbloqueo en marcha.
#[derive(Debug, Clone, PartialEq)]
pub enum InterlockStatus {
    Ok,
    /// Incumple, todavía dentro de su retardo.
    Pending(String),
    Tripped(String),
    /// Enclavado: espera rearme; dice si ya se puede rearmar.
    Latched {
        ready: bool,
    },
    Bypassed,
}

impl InterlockStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Pending(_) => "En retardo",
            Self::Tripped(_) => "Disparado",
            Self::Latched { .. } => "Enclavado",
            Self::Bypassed => "En bypass",
        }
    }
}
