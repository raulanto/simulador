use std::collections::BTreeMap;

use super::{Alert, AlertState};
use crate::id::ElementId;
use crate::sensor::{Comparison, Sensor};

/// Un umbral debe seguir cruzado este tiempo antes de levantar la alerta, para no parpadear.
pub const ALERT_DELAY_S: f64 = 3.0;

/// La alerta se resuelve cuando el valor vuelve más allá del umbral por esta fracción del rango.
const HYSTERESIS: f64 = 0.01;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlertChange {
    Raised(usize),
    Resolved(usize),
}

#[derive(Debug, Clone, Default)]
pub struct AlertBook {
    alerts: Vec<Alert>,
    /// Desde cuándo está cruzado cada umbral que aún no levanta alerta.
    crossing_since: BTreeMap<(ElementId, usize), f64>,
}

impl AlertBook {
    pub fn all(&self) -> &[Alert] {
        &self.alerts
    }

    pub fn get(&self, index: usize) -> Option<&Alert> {
        self.alerts.get(index)
    }

    pub fn open(&self) -> impl Iterator<Item = &Alert> {
        self.alerts.iter().filter(|a| a.state.is_open())
    }

    pub fn has_open_critical(&self, sensor_id: &ElementId) -> bool {
        self.open()
            .any(|a| &a.sensor_id == sensor_id && a.severity == crate::event::Severity::Critical)
    }

    /// Índice de la alerta por id, si existe.
    pub fn position(&self, id: &ElementId) -> Option<usize> {
        self.alerts.iter().position(|a| &a.id == id)
    }

    pub(crate) fn set_state(&mut self, index: usize, state: AlertState) {
        if let Some(a) = self.alerts.get_mut(index) {
            a.state = state;
        }
    }

    /// Evalúa los umbrales de un sensor con su lectura nueva.
    pub(crate) fn evaluate(&mut self, sensor: &Sensor, value: f64, now_s: f64) -> Vec<AlertChange> {
        let band = ((sensor.range.max - sensor.range.min) * HYSTERESIS).max(sensor.resolution);
        let mut changes = Vec::new();
        for (i, t) in sensor.thresholds.iter().enumerate() {
            let key = (sensor.id.clone(), i);
            let open = self.alerts.iter().position(|a| {
                a.sensor_id == sensor.id && a.threshold_index == i && a.state.is_open()
            });
            if let Some(index) = open {
                let cleared = match t.comparison {
                    Comparison::Above => value < t.value - band,
                    Comparison::Below => value > t.value + band,
                };
                if cleared {
                    self.set_state(index, AlertState::Resolved);
                    changes.push(AlertChange::Resolved(index));
                }
                continue;
            }
            if !t.is_crossed(value) {
                self.crossing_since.remove(&key);
                continue;
            }
            let since = *self.crossing_since.entry(key.clone()).or_insert(now_s);
            if now_s - since >= ALERT_DELAY_S {
                self.crossing_since.remove(&key);
                self.alerts.push(Alert {
                    id: ElementId::new(format!("al-{:04}", self.alerts.len() + 1)),
                    sensor_id: sensor.id.clone(),
                    threshold_index: i,
                    severity: t.severity,
                    value,
                    threshold: t.value,
                    state: AlertState::Active,
                    raised_at_s: now_s,
                });
                changes.push(AlertChange::Raised(self.alerts.len() - 1));
            }
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;
    use crate::test_support::sensor;

    #[test]
    fn raises_after_delay_and_resolves_past_hysteresis() {
        // Umbrales del sensor de prueba: Warning > 80, Critical > 100; rango 0-120 → banda 1,2.
        let s = sensor("tt-101", "tk-101");
        let mut book = AlertBook::default();
        assert!(book.evaluate(&s, 85.0, 0.0).is_empty());
        assert!(
            book.evaluate(&s, 79.0, 1.0).is_empty(),
            "un pico breve no alerta"
        );
        assert!(book.evaluate(&s, 85.0, 2.0).is_empty());
        assert!(book.evaluate(&s, 85.0, 4.0).is_empty());
        assert_eq!(book.evaluate(&s, 85.0, 5.0), vec![AlertChange::Raised(0)]);
        assert_eq!(book.all()[0].severity, Severity::Warning);
        // Dentro de la histéresis sigue abierta.
        assert!(book.evaluate(&s, 79.5, 6.0).is_empty());
        assert_eq!(book.evaluate(&s, 78.0, 7.0), vec![AlertChange::Resolved(0)]);
        assert!(!book.all()[0].state.is_open());
    }

    #[test]
    fn critical_is_tracked_per_sensor() {
        let s = sensor("tt-101", "tk-101");
        let mut book = AlertBook::default();
        for t in 0..=3 {
            book.evaluate(&s, 110.0, f64::from(t));
        }
        assert_eq!(book.open().count(), 2);
        assert!(book.has_open_critical(&s.id));
        assert!(!book.has_open_critical(&ElementId::new("otro")));
    }
}
