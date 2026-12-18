//! Planes de las ediciones de parámetros: borrar una secuencia, cambiar un sensor o la
//! potencia de un equipo. Se validan con el proyecto ya cambiado.

use super::Edit;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::project::Project;
use crate::sensor::Sensor;

fn validated(p: &Project, edit: Edit) -> Result<Edit, CommandError> {
    let mut check = p.clone();
    edit.apply(&mut check);
    check
        .validate()
        .map_err(|e| CommandError::InvalidParameter(e.to_string()))?;
    Ok(edit)
}

pub(super) fn remove_sequence(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let index = p
        .sequences
        .iter()
        .position(|s| &s.id == id)
        .ok_or_else(|| CommandError::UnknownSequence(id.clone()))?;
    Ok(Edit::Sequence {
        index,
        before: Some(p.sequences[index].clone()),
        after: None,
    })
}

pub(super) fn set_sensor(p: &Project, sensor: &Sensor) -> Result<Edit, CommandError> {
    let from = p
        .sensor(&sensor.id)
        .ok_or_else(|| CommandError::UnknownSensor(sensor.id.clone()))?;
    // El sensor sigue en su equipo: aquí solo cambian sus parámetros.
    if from.equipment_id != sensor.equipment_id || from.kind != sensor.kind {
        return Err(CommandError::InvalidParameter(
            "no se cambia el tipo ni el equipo del sensor".into(),
        ));
    }
    let edit = Edit::Sensor {
        from: Box::new(from.clone()),
        to: Box::new(sensor.clone()),
    };
    validated(p, edit)
}

pub(super) fn set_power(
    p: &Project,
    id: &ElementId,
    power_w: Option<f64>,
) -> Result<Edit, CommandError> {
    let e = p
        .equipment(id)
        .ok_or_else(|| CommandError::UnknownEquipment(id.clone()))?;
    if power_w.is_some_and(|w| !w.is_finite() || w < 0.0) {
        return Err(CommandError::InvalidParameter(
            "la potencia va de 0 W en adelante".into(),
        ));
    }
    Ok(Edit::Power {
        id: id.clone(),
        from: e.power_w,
        to: power_w,
    })
}
