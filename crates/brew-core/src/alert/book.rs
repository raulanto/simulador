use std::collections::BTreeMap;

use super::{Alert, AlertSource, AlertState};
use crate::id::ElementId;
use crate::sensor::{AlarmMode, Diagnosis, Ne107, Sensor};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlertChange {
    Raised(usize),
    /// La condición desapareció: queda `ReturnUnacknowledged` o `Resolved`.
    Cleared(usize),
}

/// Lo que se espera de una alarma que aún no cambia: desde cuándo cruza o desde cuándo está
/// despejada.
type Key = (ElementId, usize);

#[derive(Debug, Clone, Default)]
pub struct AlertBook {
    alerts: Vec<Alert>,
    crossing_since: BTreeMap<Key, f64>,
    clear_since: BTreeMap<Key, f64>,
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

    /// Una alerta crítica activa en el sensor (dispara los interbloqueos que dependen de él).
    pub fn has_open_critical(&self, sensor_id: &ElementId) -> bool {
        self.alerts.iter().any(|a| {
            &a.sensor_id == sensor_id
                && a.state.is_active()
                && a.severity == crate::event::Severity::Critical
        })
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

    fn active(&self, sensor: &ElementId, which: impl Fn(AlertSource) -> bool) -> Option<usize> {
        self.alerts
            .iter()
            .position(|a| &a.sensor_id == sensor && a.state.is_active() && which(a.source))
    }

    fn raise(
        &mut self,
        sensor: &Sensor,
        source: AlertSource,
        value: f64,
        limit: f64,
        now_s: f64,
    ) -> usize {
        let severity = match source {
            AlertSource::Alarm { priority, .. } => priority.severity(),
            AlertSource::Diagnostic(s) => s.severity(),
        };
        self.alerts.push(Alert {
            id: ElementId::new(format!("al-{:04}", self.alerts.len() + 1)),
            sensor_id: sensor.id.clone(),
            source,
            severity,
            value,
            threshold: limit,
            state: AlertState::Active,
            raised_at_s: now_s,
        });
        self.alerts.len() - 1
    }

    /// Desactiva: si nadie la reconoció queda en retorno sin reconocer.
    fn clear(&mut self, index: usize) {
        if let Some(a) = self.alerts.get_mut(index) {
            a.state = match a.state {
                AlertState::Active => AlertState::ReturnUnacknowledged,
                _ => AlertState::Resolved,
            };
        }
    }

    /// Evalúa las alarmas en servicio de un sensor con su lectura nueva.
    pub(crate) fn evaluate(&mut self, sensor: &Sensor, value: f64, now_s: f64) -> Vec<AlertChange> {
        let mut changes = Vec::new();
        for (i, alarm) in sensor.alarms.iter().enumerate() {
            let key = (sensor.id.clone(), i);
            let mine = |s: AlertSource| matches!(s, AlertSource::Alarm { index, .. } if index == i);
            if let Some(index) = self.active(&sensor.id, mine) {
                self.crossing_since.remove(&key);
                if !alarm.is_cleared(value) {
                    self.clear_since.remove(&key);
                    continue;
                }
                let since = *self.clear_since.entry(key.clone()).or_insert(now_s);
                if now_s - since >= alarm.off_delay_s {
                    self.clear_since.remove(&key);
                    self.clear(index);
                    changes.push(AlertChange::Cleared(index));
                }
                continue;
            }
            if alarm.mode != AlarmMode::InService || !alarm.is_crossed(value) {
                self.crossing_since.remove(&key);
                continue;
            }
            let since = *self.crossing_since.entry(key.clone()).or_insert(now_s);
            if now_s - since >= alarm.on_delay_s {
                self.crossing_since.remove(&key);
                let source = AlertSource::Alarm {
                    index: i,
                    limit: alarm.limit,
                    priority: alarm.priority,
                };
                changes.push(AlertChange::Raised(self.raise(
                    sensor,
                    source,
                    value,
                    alarm.value,
                    now_s,
                )));
            }
        }
        changes
    }

    /// Alerta de diagnóstico: se levanta con un estado NE 107 distinto de OK y se despeja
    /// cuando vuelve a OK; si cambia de estado, la anterior se despeja y se levanta la nueva.
    pub(crate) fn evaluate_diagnosis(
        &mut self,
        sensor: &Sensor,
        d: Diagnosis,
        value: f64,
        now_s: f64,
    ) -> Vec<AlertChange> {
        let mut changes = Vec::new();
        let open = self.active(&sensor.id, |s| matches!(s, AlertSource::Diagnostic(_)));
        let current = open.and_then(|i| match self.alerts[i].source {
            AlertSource::Diagnostic(s) => Some(s),
            AlertSource::Alarm { .. } => None,
        });
        if current == Some(d.status) || (current.is_none() && d.status == Ne107::Ok) {
            return changes;
        }
        if let Some(i) = open {
            self.clear(i);
            changes.push(AlertChange::Cleared(i));
        }
        if d.status != Ne107::Ok {
            let i = self.raise(
                sensor,
                AlertSource::Diagnostic(d.status),
                value,
                d.ma.unwrap_or(f64::NAN),
                now_s,
            );
            changes.push(AlertChange::Raised(i));
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Severity;
    use crate::sensor::SensorFault;
    use crate::test_support::sensor;

    #[test]
    fn raises_after_on_delay_and_clears_past_deadband() {
        // Alarmas del sensor de prueba: H > 80 (media), HH > 100 (alta); banda 1,2; 3 s.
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
        // Dentro de la banda muerta sigue activa.
        assert!(book.evaluate(&s, 79.5, 6.0).is_empty());
        assert_eq!(book.evaluate(&s, 78.0, 7.0), vec![AlertChange::Cleared(0)]);
        assert_eq!(book.all()[0].state, AlertState::ReturnUnacknowledged);
        assert!(book.all()[0].state.is_open() && book.all()[0].state.needs_ack());
    }

    #[test]
    fn acknowledged_alarm_returns_to_normal_and_off_delay_waits() {
        let mut s = sensor("tt-101", "tk-101");
        s.alarms[0].off_delay_s = 5.0;
        let mut book = AlertBook::default();
        for t in 0..=3 {
            book.evaluate(&s, 85.0, f64::from(t));
        }
        book.set_state(0, AlertState::Acknowledged);
        assert!(book.evaluate(&s, 70.0, 4.0).is_empty());
        assert!(
            book.evaluate(&s, 70.0, 8.0).is_empty(),
            "retardo de desactivación"
        );
        assert_eq!(book.evaluate(&s, 70.0, 9.0), vec![AlertChange::Cleared(0)]);
        assert_eq!(book.all()[0].state, AlertState::Resolved);
    }

    #[test]
    fn suppressed_and_out_of_service_alarms_do_not_annunciate() {
        let mut s = sensor("tt-101", "tk-101");
        s.alarms[0].mode = AlarmMode::Suppressed;
        s.alarms[1].mode = AlarmMode::OutOfService;
        let mut book = AlertBook::default();
        for t in 0..10 {
            assert!(book.evaluate(&s, 110.0, f64::from(t)).is_empty());
        }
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

    #[test]
    fn diagnosis_raises_changes_and_clears() {
        let s = sensor("tt-101", "tk-101");
        let mut book = AlertBook::default();
        let d = |status| Diagnosis {
            status,
            ma: Some(0.0),
            fault: Some(SensorFault::OpenLoop),
        };
        assert!(
            book.evaluate_diagnosis(&s, Diagnosis::default(), 20.0, 0.0)
                .is_empty()
        );
        assert_eq!(
            book.evaluate_diagnosis(&s, d(Ne107::Failure), 20.0, 1.0),
            vec![AlertChange::Raised(0)]
        );
        assert!(book.has_open_critical(&s.id));
        assert!(
            book.evaluate_diagnosis(&s, d(Ne107::Failure), 20.0, 2.0)
                .is_empty()
        );
        assert_eq!(
            book.evaluate_diagnosis(&s, Diagnosis::default(), 20.0, 3.0),
            vec![AlertChange::Cleared(0)]
        );
        assert!(!book.has_open_critical(&s.id));
    }
}
