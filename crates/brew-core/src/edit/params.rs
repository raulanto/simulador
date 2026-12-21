//! Planes de las ediciones de parámetros: borrar una secuencia, cambiar un sensor o la
//! potencia de un equipo. Se validan con el proyecto ya cambiado.

use super::Edit;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::project::Project;
use crate::sensor::Sensor;

pub(super) fn validated(p: &Project, edit: Edit) -> Result<Edit, CommandError> {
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
    // La simulación del instrumento solo se toca en modo prueba.
    if p.mode == crate::Mode::Real && from.sim != sensor.sim {
        return Err(CommandError::RealMode);
    }
    if let Some(problem) = super::sensor::tag_problem(p, from, sensor) {
        return Err(CommandError::InvalidParameter(problem));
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

pub(super) fn set_component(
    p: &Project,
    ty: &crate::catalog::ComponentType,
) -> Result<Edit, CommandError> {
    if let Some(problem) = ty.problem() {
        return Err(CommandError::InvalidParameter(problem));
    }
    let index = p.catalog.iter().position(|t| t.id == ty.id);
    let clash = p
        .catalog
        .iter()
        .any(|t| t.id != ty.id && t.prefix == ty.prefix);
    if clash {
        return Err(CommandError::InvalidParameter(format!(
            "otro tipo ya usa el prefijo {}",
            ty.prefix
        )));
    }
    let from = index.map(|i| Box::new(p.catalog[i].clone()));
    if let Some(old) = &from
        && old.model != ty.model
        && p.equipment
            .iter()
            .any(|e| e.component.as_ref() == Some(&ty.id))
    {
        return Err(CommandError::InvalidParameter(format!(
            "«{}» está en el plano: su modelo de simulación no se puede cambiar",
            old.name
        )));
    }
    Ok(Edit::Component {
        index: index.unwrap_or(p.catalog.len()),
        from,
        to: Some(Box::new(ty.clone())),
    })
}

pub(super) fn remove_component(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let index = p.catalog.iter().position(|t| &t.id == id).ok_or_else(|| {
        CommandError::InvalidParameter(format!("el catálogo no tiene el tipo {id}"))
    })?;
    let used: Vec<&str> = p
        .equipment
        .iter()
        .filter(|e| p.component_of(e).is_some_and(|t| &t.id == id))
        .map(|e| e.tag.as_str())
        .collect();
    if !used.is_empty() {
        return Err(CommandError::InvalidParameter(format!(
            "«{}» se usa en el plano: {}",
            p.catalog[index].name,
            used.join(", ")
        )));
    }
    Ok(Edit::Component {
        index,
        from: Some(Box::new(p.catalog[index].clone())),
        to: None,
    })
}

pub(super) fn set_info(
    p: &Project,
    name: &str,
    settings: &crate::settings::Settings,
) -> Result<Edit, CommandError> {
    if name.trim().is_empty() {
        return Err(CommandError::InvalidParameter(
            "el proyecto necesita nombre".into(),
        ));
    }
    if let Some(problem) = settings.problems().first() {
        return Err(CommandError::InvalidParameter(problem.text.clone()));
    }
    Ok(Edit::Info {
        from: Box::new((p.name.clone(), p.settings.clone())),
        to: Box::new((name.trim().to_string(), settings.clone())),
    })
}
