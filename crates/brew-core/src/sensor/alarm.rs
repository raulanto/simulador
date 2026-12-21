//! Alarmas de proceso por sensor según ISA-18.2 / IEC 62682: límite HH, H, L o LL, prioridad,
//! banda muerta y retardos de activación y desactivación. El estado de cada alarma levantada
//! (no reconocida, reconocida, retorno sin reconocer) vive en `alert::AlertBook`; aquí va su
//! configuración y su modo (en servicio, suprimida o fuera de servicio).

use serde::{Deserialize, Serialize};

use crate::event::{Severity, UserId};

/// Límite de la alarma: dos altos y dos bajos.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Default,
)]
pub enum Limit {
    HighHigh,
    #[default]
    High,
    Low,
    LowLow,
}

impl Limit {
    pub const ALL: [Self; 4] = [Self::HighHigh, Self::High, Self::Low, Self::LowLow];

    pub fn code(self) -> &'static str {
        match self {
            Self::HighHigh => "HH",
            Self::High => "H",
            Self::Low => "L",
            Self::LowLow => "LL",
        }
    }

    /// Alta: se activa por encima del valor.
    pub fn is_high(self) -> bool {
        matches!(self, Self::HighHigh | Self::High)
    }
}

/// Prioridad ISA-18.2: dice qué tan pronto hay que responder.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Default,
)]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::Urgent];

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Baja",
            Self::Medium => "Media",
            Self::High => "Alta",
            Self::Urgent => "Crítica",
        }
    }

    /// La severidad del evento y de la alerta: Alta y Urgente son críticas y disparan los
    /// interbloqueos que dependen de ellas.
    pub fn severity(self) -> Severity {
        match self {
            Self::Low => Severity::Info,
            Self::Medium => Severity::Warning,
            Self::High | Self::Urgent => Severity::Critical,
        }
    }
}

/// Modo de la alarma: suprimida (no se anuncia, por diseño o por el operador) o fuera de
/// servicio (en mantenimiento). En los dos casos no levanta alertas nuevas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AlarmMode {
    #[default]
    InService,
    Suppressed,
    OutOfService,
}

impl AlarmMode {
    pub const ALL: [Self; 3] = [Self::InService, Self::Suppressed, Self::OutOfService];

    pub fn label(self) -> &'static str {
        match self {
            Self::InService => "En servicio",
            Self::Suppressed => "Suprimida",
            Self::OutOfService => "Fuera de servicio",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Alarm {
    pub limit: Limit,
    /// Valor del límite, en la unidad SI del sensor.
    pub value: f64,
    pub priority: Priority,
    /// Banda muerta, en la unidad SI del sensor: para despejarse, el valor tiene que volver
    /// más allá del límite por esta cantidad.
    #[serde(default)]
    pub deadband: f64,
    /// El límite debe seguir cruzado este tiempo para activarse, en s.
    #[serde(default)]
    pub on_delay_s: f64,
    /// El valor debe seguir despejado este tiempo para desactivarse, en s.
    #[serde(default)]
    pub off_delay_s: f64,
    #[serde(default)]
    pub mode: AlarmMode,
    /// Por qué está suprimida o fuera de servicio, y quién la puso así.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mode_reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_by: Option<UserId>,
    /// Mensaje que ve el operador y qué debe hacer (ISA-18.2, racionalización).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub action: String,
}

impl Alarm {
    pub fn severity(&self) -> Severity {
        self.priority.severity()
    }

    pub fn is_crossed(&self, value: f64) -> bool {
        if self.limit.is_high() {
            value > self.value
        } else {
            value < self.value
        }
    }

    /// Volvió más allá de la banda muerta.
    pub fn is_cleared(&self, value: f64) -> bool {
        if self.limit.is_high() {
            value < self.value - self.deadband
        } else {
            value > self.value + self.deadband
        }
    }

    /// Lo que falla para guardarla, si algo.
    pub fn problem(&self) -> Option<&'static str> {
        if !self.value.is_finite() {
            Some("el límite debe ser un número")
        } else if !(self.deadband.is_finite() && self.deadband >= 0.0) {
            Some("la banda muerta va de 0 en adelante")
        } else if !(self.on_delay_s >= 0.0 && self.off_delay_s >= 0.0) {
            Some("los retardos van de 0 s en adelante")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_and_low_limits_with_deadband() {
        let hi = Alarm {
            limit: Limit::High,
            value: 80.0,
            priority: Priority::Medium,
            deadband: 1.0,
            on_delay_s: 3.0,
            off_delay_s: 0.0,
            mode: AlarmMode::InService,
            ..Default::default()
        };
        assert!(hi.is_crossed(80.5) && !hi.is_crossed(80.0));
        assert!(!hi.is_cleared(79.5) && hi.is_cleared(78.9));
        let lo = Alarm {
            limit: Limit::LowLow,
            value: 5.0,
            ..hi.clone()
        };
        assert!(lo.is_crossed(4.0) && lo.is_cleared(6.5) && !lo.is_cleared(5.5));
        assert_eq!(Priority::Urgent.severity(), Severity::Critical);
        assert_eq!(hi.problem(), None);
    }
}
