//! Alertas: evaluación con cada lectura y reconocimiento por el operador.

use super::{Change, Plant};
use crate::alert::{AlertChange, AlertState};
use crate::command::CommandError;
use crate::event::EventKind;
use crate::id::ElementId;

impl Plant {
    pub(super) fn evaluate_alerts(&mut self) {
        let mut changes = Vec::new();
        for s in &self.project.sensors {
            if let Some(v) = self.readings.get(&s.id) {
                changes.extend(self.alerts.evaluate(s, *v, self.sim_time_s));
            }
        }
        for change in changes {
            let (AlertChange::Raised(i) | AlertChange::Resolved(i)) = change;
            let Some(a) = self.alerts.get(i).cloned() else {
                continue;
            };
            let kind = match change {
                AlertChange::Raised(_) => EventKind::AlertRaised {
                    alert_id: a.id.clone(),
                    severity: a.severity,
                    value: a.value,
                    threshold: a.threshold,
                },
                AlertChange::Resolved(_) => EventKind::AlertResolved {
                    alert_id: a.id.clone(),
                },
            };
            let severity = match change {
                AlertChange::Raised(_) => a.severity,
                AlertChange::Resolved(_) => crate::event::Severity::Info,
            };
            self.emit(a.sensor_id, severity, kind);
        }
    }

    pub(super) fn acknowledge(&mut self, id: &ElementId) -> Result<Change, CommandError> {
        let i = self
            .alerts
            .position(id)
            .ok_or_else(|| CommandError::UnknownAlert(id.clone()))?;
        let Some(a) = self.alerts.get(i) else {
            return Err(CommandError::UnknownAlert(id.clone()));
        };
        if a.state != AlertState::Active {
            return Err(CommandError::AlertNotActive(id.clone()));
        }
        let sensor = a.sensor_id.clone();
        self.alerts.set_state(i, AlertState::Acknowledged);
        Ok((
            sensor,
            EventKind::AlertAcknowledged {
                alert_id: id.clone(),
            },
        ))
    }
}
