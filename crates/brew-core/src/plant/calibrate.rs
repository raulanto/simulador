//! Calibración de un sensor: offset y ganancia nuevos con el registro de quién, cuándo y qué
//! valores tenía antes. Es una operación con evento, no una edición que se deshace.

use super::{Change, Plant};
use crate::command::CommandError;
use crate::event::{EventKind, SafetyEvent};
use crate::id::ElementId;
use crate::sensor::Calibration;

impl Plant {
    pub(super) fn calibrate(
        &mut self,
        id: &ElementId,
        offset: f64,
        gain: f64,
    ) -> Result<Change, CommandError> {
        if !(offset.is_finite() && gain.is_finite() && gain > 0.0) {
            return Err(CommandError::InvalidParameter(
                "el offset debe ser un número y la ganancia mayor que 0".into(),
            ));
        }
        let (at, by) = (self.wall_time, self.actor.clone());
        let s = self
            .project
            .sensors
            .iter_mut()
            .find(|s| &s.id == id)
            .ok_or_else(|| CommandError::UnknownSensor(id.clone()))?;
        let from = (s.offset, s.gain);
        (s.offset, s.gain) = (offset, gain);
        s.calibration = Some(Calibration {
            at,
            by,
            from,
            to: (offset, gain),
        });
        let tag = s.tag.clone();
        Ok((
            id.clone(),
            EventKind::Safety(SafetyEvent::SensorCalibrated {
                tag,
                from,
                to: (offset, gain),
            }),
        ))
    }
}
