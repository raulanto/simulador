//! Sensores: parámetros, calibración, alarmas ISA-18.2, unidad de visualización y diagnóstico
//! NAMUR NE 107 / NE 43.

mod alarm;
pub mod alarm_check;
pub mod diagnostic;
mod kind;
mod location;
mod mount;
pub mod sim;

pub use alarm::{Alarm, AlarmMode, Limit, Priority};
pub use diagnostic::{Diagnosis, Ne107, SensorFault};
pub use kind::SensorKind;
pub use location::{BubbleLine, BubbleShape, Location};
pub use mount::{Calibration, PipeMount};
pub use sim::{Profile, SensorSim};

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::units::{DisplayUnit, Range, Unit};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    pub id: ElementId,
    pub tag: String,
    pub kind: SensorKind,
    pub unit: Unit,
    /// Equipo donde está montado.
    pub equipment_id: ElementId,
    /// Tipo de instrumento del catálogo del proyecto (esquema 9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument: Option<ElementId>,
    pub range: Range,
    pub resolution: f64,
    pub offset: f64,
    pub gain: f64,
    pub period_s: f64,
    /// Desviación estándar del ruido simulado, en la unidad del sensor.
    pub noise: f64,
    /// Alarmas de proceso (esquema 10; antes, umbrales).
    #[serde(default)]
    pub alarms: Vec<Alarm>,
    /// Unidad en que se muestra y se captura; sin ella, la del proyecto para su variable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<DisplayUnit>,
    /// Falla simulada (modo prueba).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault: Option<SensorFault>,
    /// Dónde se lee, para la burbuja ISA-5.1 del plano.
    #[serde(default, skip_serializing_if = "Location::is_field")]
    pub location: Location,
    /// En una tubería (esquema 11); sin esto, en su equipo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipe: Option<PipeMount>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibration: Option<Calibration>,
    /// Simulación del instrumento en modo prueba (esquema 13).
    #[serde(default, skip_serializing_if = "SensorSim::is_default")]
    pub sim: SensorSim,
}

impl Sensor {
    /// Aplica la calibración (ganancia y offset) a un valor crudo.
    pub fn calibrate(&self, raw: f64) -> f64 {
        raw * self.gain + self.offset
    }

    /// La alarma en servicio más severa que cruza el valor, si hay alguna.
    pub fn worst_alarm(&self, value: f64) -> Option<&Alarm> {
        self.alarms
            .iter()
            .filter(|a| a.mode == AlarmMode::InService && a.is_crossed(value))
            .max_by_key(|a| {
                (
                    a.priority,
                    a.limit == Limit::HighHigh || a.limit == Limit::LowLow,
                )
            })
    }

    /// Parámetros con sentido físico: rango creciente, resolución, ganancia y periodo positivos.
    pub fn has_valid_params(&self) -> bool {
        self.range.min < self.range.max
            && self.resolution > 0.0
            && self.gain != 0.0
            && self.period_s > 0.0
            && self.noise >= 0.0
            && self.sim.problems().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use crate::event::Severity;
    use crate::test_support::sensor;

    #[test]
    fn calibration_and_thresholds() {
        let s = sensor("tt-101", "tk-101");
        assert!((s.calibrate(100.0) - 100.5).abs() < 1e-9);
        assert_eq!(s.worst_alarm(50.0).map(|a| a.severity()), None);
        assert_eq!(
            s.worst_alarm(90.0).map(|a| a.severity()),
            Some(Severity::Warning)
        );
        assert_eq!(
            s.worst_alarm(105.0).map(|a| a.severity()),
            Some(Severity::Critical)
        );
    }
}
