//! Encender y apagar: validación contra el modo, el paro de emergencia, el estado y los interbloqueos.

use super::{Change, Plant};
use crate::command::CommandError;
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
            if let Some(why) = self.unpowered(id) {
                return Err(CommandError::Interlock(id.clone(), why));
            }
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
}
