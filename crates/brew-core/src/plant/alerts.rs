//! Alertas: diagnóstico NE 107 de cada lectura, evaluación de las alarmas ISA-18.2 y
//! reconocimiento por el operador.

use super::{Change, Plant};
use crate::alert::{AlertChange, AlertState};
use crate::catalog::Signal;
use crate::command::CommandError;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::sensor::Sensor;
use crate::sensor::diagnostic::diagnose;
use crate::units::Range;

impl Plant {
    /// Rango LRV–URV calibrado (el del sensor, dentro de los límites del tipo) y si la señal
    /// es 4–20 mA (la del tipo; sin tipo se supone 4–20 mA).
    pub fn signal_range(&self, s: &Sensor) -> (Range, bool) {
        let current = s
            .instrument
            .as_ref()
            .and_then(|id| self.project.instruments.iter().find(|i| &i.id == id))
            .is_none_or(|i| matches!(i.signal, Signal::Current4To20 | Signal::Current4To20Hart));
        (s.range, current)
    }

    /// Diagnostica cada lectura nueva y aparta las que no son confiables (NE 107 F o C):
    /// interbloqueos, etapas y secuencias las ven como «sin lectura».
    pub(super) fn diagnose_readings(&mut self) {
        self.diagnostics.clear();
        for s in &self.project.sensors {
            let Some(v) = self.readings.get(&s.id).copied() else {
                continue;
            };
            let (range, current) = self.signal_range(s);
            let d = diagnose(v, range, s.fault, current);
            self.diagnostics.insert(s.id.clone(), d);
        }
        let bad: Vec<ElementId> = self
            .diagnostics
            .iter()
            .filter(|(_, d)| !d.status.reliable())
            .map(|(id, _)| id.clone())
            .collect();
        for id in &bad {
            if let Some(v) = self.readings.remove(id) {
                self.unreliable.insert(id.clone(), v);
            }
        }
    }

    pub(super) fn evaluate_alerts(&mut self) {
        let mut changes = Vec::new();
        for s in &self.project.sensors {
            if let Some(v) = self.readings.get(&s.id) {
                changes.extend(self.alerts.evaluate(s, *v, self.sim_time_s));
            }
            if let Some(d) = self.diagnostics.get(&s.id) {
                let v = self.reading_or_raw(&s.id).unwrap_or(f64::NAN);
                changes.extend(self.alerts.evaluate_diagnosis(s, *d, v, self.sim_time_s));
            }
        }
        for change in changes {
            let (AlertChange::Raised(i) | AlertChange::Cleared(i)) = change;
            let Some(a) = self.alerts.get(i).cloned() else {
                continue;
            };
            let (severity, kind) = match change {
                AlertChange::Raised(_) => (
                    a.severity,
                    EventKind::AlertRaised {
                        alert_id: a.id.clone(),
                        severity: a.severity,
                        value: a.value,
                        threshold: a.threshold,
                        source: a.source.code(),
                    },
                ),
                AlertChange::Cleared(_) if a.state == AlertState::ReturnUnacknowledged => (
                    Severity::Info,
                    EventKind::AlertReturned {
                        alert_id: a.id.clone(),
                    },
                ),
                AlertChange::Cleared(_) => (
                    Severity::Info,
                    EventKind::AlertResolved {
                        alert_id: a.id.clone(),
                    },
                ),
            };
            self.emit(a.sensor_id, severity, kind);
        }
    }

    /// La lectura, aunque no sea confiable (para mostrarla junto a su diagnóstico).
    pub fn reading_or_raw(&self, id: &ElementId) -> Option<f64> {
        self.readings
            .get(id)
            .or_else(|| self.unreliable.get(id))
            .copied()
    }

    /// Reconocer: la activa pasa a reconocida y la que ya volvió a lo normal, a normal.
    pub(super) fn acknowledge(&mut self, id: &ElementId) -> Result<Change, CommandError> {
        let i = self
            .alerts
            .position(id)
            .ok_or_else(|| CommandError::UnknownAlert(id.clone()))?;
        let Some(a) = self.alerts.get(i) else {
            return Err(CommandError::UnknownAlert(id.clone()));
        };
        let next = match a.state {
            AlertState::Active => AlertState::Acknowledged,
            AlertState::ReturnUnacknowledged => AlertState::Resolved,
            _ => return Err(CommandError::AlertNotActive(id.clone())),
        };
        let sensor = a.sensor_id.clone();
        self.alerts.set_state(i, next);
        Ok((
            sensor,
            EventKind::AlertAcknowledged {
                alert_id: id.clone(),
            },
        ))
    }
}
