//! Encender y apagar: validación contra el modo, el paro de emergencia, el estado y los interbloqueos.

use super::{Change, Plant};
use crate::command::CommandError;
use crate::condition::check_all;
use crate::equipment::EquipmentState;
use crate::event::EventKind;
use crate::id::ElementId;
use crate::project::Mode;

impl Plant {
    pub(super) fn operate(
        &mut self,
        id: &ElementId,
        to: EquipmentState,
    ) -> Result<Change, CommandError> {
        if self.project.mode == Mode::Real {
            return Err(CommandError::RealMode);
        }
        let from = self
            .project
            .equipment(id)
            .map(|e| e.state)
            .ok_or_else(|| CommandError::UnknownEquipment(id.clone()))?;
        if to == EquipmentState::On {
            if self.emergency {
                return Err(CommandError::EmergencyActive);
            }
            self.interlock_status(id)
                .map_err(|reason| CommandError::Interlock(id.clone(), reason))?;
        }
        if !from.can_go_to(to) {
            return Err(CommandError::InvalidTransition {
                id: id.clone(),
                from: from.label(),
                to: to.label(),
            });
        }
        self.set_state(id, to);
        Ok((id.clone(), EventKind::EquipmentStateChanged { from, to }))
    }

    pub(super) fn set_state(&mut self, id: &ElementId, to: EquipmentState) {
        if let Some(e) = self.project.equipment_mut(id) {
            e.state = to;
        }
    }

    /// Si el equipo puede encender ahora; `Err` dice por qué no.
    pub fn interlock_status(&self, id: &ElementId) -> Result<(), String> {
        if self.emergency {
            return Err("paro de emergencia activo".into());
        }
        let ctx = self.context(0.0);
        for il in self
            .project
            .interlocks
            .iter()
            .filter(|i| &i.equipment_id == id)
        {
            let bad = |c: &crate::condition::Condition| {
                c.sensor()
                    .is_some_and(|s| !self.diagnosis(s).status.reliable())
            };
            if il.on_bad_signal == crate::interlock::BadSignal::Trip
                && let Some(s) = il
                    .conditions
                    .iter()
                    .find(|c| bad(c))
                    .and_then(|c| c.sensor())
            {
                let tag = self
                    .project
                    .sensor(s)
                    .map_or(s.0.as_str(), |s| s.tag.as_str());
                let status = self.diagnosis(s).status;
                return Err(format!(
                    "{} (lectura no confiable de {tag}: NE 107 {}, {})",
                    il.description,
                    status.code(),
                    status.label().to_lowercase()
                ));
            }
            let usable: Vec<_> = il.conditions.iter().filter(|c| !bad(c)).cloned().collect();
            check_all(&usable, &ctx).map_err(|r| format!("{} ({r})", il.description))?;
            // Una alerta crítica en un sensor del que depende el interbloqueo lo dispara.
            if let Some(s) = usable
                .iter()
                .filter_map(|c| c.sensor())
                .find(|s| self.alerts.has_open_critical(s))
            {
                let tag = self
                    .project
                    .sensor(s)
                    .map_or(s.0.as_str(), |s| s.tag.as_str());
                return Err(format!("{} (alerta crítica en {tag})", il.description));
            }
        }
        Ok(())
    }
}
