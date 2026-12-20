//! Sensores: parámetros, calibración y umbrales de alerta.

mod kind;
mod thresholds;

pub use kind::SensorKind;
pub use thresholds::{Comparison, Threshold};

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::units::{Range, Unit};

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
    #[serde(default)]
    pub thresholds: Vec<Threshold>,
}

impl Sensor {
    /// Aplica la calibración (ganancia y offset) a un valor crudo.
    pub fn calibrate(&self, raw: f64) -> f64 {
        raw * self.gain + self.offset
    }

    /// El umbral más severo que cruza el valor, si hay alguno.
    pub fn worst_threshold(&self, value: f64) -> Option<&Threshold> {
        self.thresholds
            .iter()
            .filter(|t| t.is_crossed(value))
            .max_by_key(|t| t.severity)
    }

    /// Parámetros con sentido físico: rango creciente, resolución, ganancia y periodo positivos.
    pub fn has_valid_params(&self) -> bool {
        self.range.min < self.range.max
            && self.resolution > 0.0
            && self.gain != 0.0
            && self.period_s > 0.0
            && self.noise >= 0.0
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
        assert_eq!(s.worst_threshold(50.0), None);
        assert_eq!(
            s.worst_threshold(90.0).map(|t| t.severity),
            Some(Severity::Warning)
        );
        assert_eq!(
            s.worst_threshold(105.0).map(|t| t.severity),
            Some(Severity::Critical)
        );
    }
}
