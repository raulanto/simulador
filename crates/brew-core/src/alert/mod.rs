//! Alertas a partir de los umbrales de los sensores, con retardo e histéresis.

mod book;

pub use book::{ALERT_DELAY_S, AlertBook, AlertChange};

use serde::{Deserialize, Serialize};

use crate::event::Severity;
use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertState {
    Active,
    Acknowledged,
    Resolved,
}

impl AlertState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Activa",
            Self::Acknowledged => "Reconocida",
            Self::Resolved => "Resuelta",
        }
    }

    pub fn is_open(self) -> bool {
        self != Self::Resolved
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub id: ElementId,
    pub sensor_id: ElementId,
    /// Qué umbral del sensor la levantó.
    pub threshold_index: usize,
    pub severity: Severity,
    /// Valor medido al levantarse.
    pub value: f64,
    pub threshold: f64,
    pub state: AlertState,
    /// Tiempo de simulación al levantarse, en s.
    pub raised_at_s: f64,
}
