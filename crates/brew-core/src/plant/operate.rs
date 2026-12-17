//! Encender y apagar: validación contra el estado del equipo.

use super::Plant;
use crate::command::CommandError;
use crate::equipment::EquipmentState;
use crate::event::EventKind;
use crate::id::ElementId;

impl Plant {
    pub(super) fn operate(
        &mut self,
        id: &ElementId,
        to: EquipmentState,
    ) -> Result<(ElementId, EventKind), CommandError> {
        let eq = self
            .project
            .equipment_mut(id)
            .ok_or_else(|| CommandError::UnknownEquipment(id.clone()))?;
        let from = eq.state;
        if !from.can_go_to(to) {
            return Err(CommandError::InvalidTransition {
                id: id.clone(),
                from: from.label(),
                to: to.label(),
            });
        }
        eq.state = to;
        Ok((id.clone(), EventKind::EquipmentStateChanged { from, to }))
    }
}
