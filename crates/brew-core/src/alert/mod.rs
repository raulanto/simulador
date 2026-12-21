//! Alertas de los sensores según ISA-18.2: las de proceso salen de las alarmas del sensor
//! (límite, prioridad, banda muerta y retardos) y las de diagnóstico, del estado NAMUR NE 107
//! del instrumento.

mod book;

pub use book::{AlertBook, AlertChange};

use serde::{Deserialize, Serialize};

use crate::event::Severity;
use crate::id::ElementId;
use crate::sensor::{Limit, Ne107, Priority};

/// Estados de ISA-18.2 de una alarma anunciada. «Normal» es `Resolved`; la suprimida y la
/// fuera de servicio son modos de la alarma del sensor (`AlarmMode`) y no levantan alertas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertState {
    /// Activa sin reconocer.
    Active,
    /// Activa y reconocida.
    Acknowledged,
    /// Volvió a lo normal pero nadie la reconoció.
    ReturnUnacknowledged,
    Resolved,
}

impl AlertState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "No reconocida",
            Self::Acknowledged => "Reconocida",
            Self::ReturnUnacknowledged => "Retorno sin reconocer",
            Self::Resolved => "Normal",
        }
    }

    /// Sigue en la lista: activa o esperando que la reconozcan.
    pub fn is_open(self) -> bool {
        self != Self::Resolved
    }

    /// La condición sigue presente.
    pub fn is_active(self) -> bool {
        matches!(self, Self::Active | Self::Acknowledged)
    }

    /// Se puede reconocer.
    pub fn needs_ack(self) -> bool {
        matches!(self, Self::Active | Self::ReturnUnacknowledged)
    }
}

/// Qué levantó la alerta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlertSource {
    /// La alarma `index` del sensor.
    Alarm {
        index: usize,
        limit: Limit,
        priority: Priority,
    },
    /// El diagnóstico del instrumento.
    Diagnostic(Ne107),
}

impl AlertSource {
    /// `H`, `LL`, `NE 107 F`…
    pub fn code(self) -> String {
        match self {
            Self::Alarm { limit, .. } => limit.code().into(),
            Self::Diagnostic(s) => format!("NE 107 {}", s.code()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    pub id: ElementId,
    pub sensor_id: ElementId,
    pub source: AlertSource,
    pub severity: Severity,
    /// Valor medido al levantarse.
    pub value: f64,
    /// Límite de la alarma; en las de diagnóstico, la corriente del lazo o NaN.
    pub threshold: f64,
    pub state: AlertState,
    /// Tiempo de simulación al levantarse, en s.
    pub raised_at_s: f64,
}
