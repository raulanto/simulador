//! Tipos de instrumento y sensores montados: crear, cambiar y quitar, con las reglas de
//! ISA-5.1 para el tag y sin dejar referencias colgadas.

use super::Edit;
use super::params::validated;
use crate::catalog::{InstrumentType, isa};
use crate::command::CommandError;
use crate::id::ElementId;
use crate::project::Project;
use crate::sensor::Sensor;

fn users<'a>(p: &'a Project, id: &ElementId) -> Vec<&'a str> {
    p.sensors
        .iter()
        .filter(|s| s.instrument.as_ref() == Some(id))
        .map(|s| s.tag.as_str())
        .collect()
}

pub(super) fn set_instrument(p: &Project, ty: &InstrumentType) -> Result<Edit, CommandError> {
    if let Some(problem) = ty.problem() {
        return Err(CommandError::InvalidParameter(problem));
    }
    let index = p.instruments.iter().position(|t| t.id == ty.id);
    let from = index.map(|i| Box::new(p.instruments[i].clone()));
    let used = users(p, &ty.id);
    if let Some(old) = &from
        && !used.is_empty()
        && (old.variable != ty.variable || old.function != ty.function)
    {
        return Err(CommandError::InvalidParameter(format!(
            "«{}» está montado ({}): su variable y su función no cambian, porque definen el tag",
            old.name,
            used.join(", ")
        )));
    }
    validated(
        p,
        Edit::Instrument {
            index: index.unwrap_or(p.instruments.len()),
            from,
            to: Some(Box::new(ty.clone())),
        },
    )
}

pub(super) fn remove_instrument(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let index = p
        .instruments
        .iter()
        .position(|t| &t.id == id)
        .ok_or_else(|| {
            CommandError::InvalidParameter(format!("el catálogo no tiene el instrumento {id}"))
        })?;
    let used = users(p, id);
    if !used.is_empty() {
        return Err(CommandError::InvalidParameter(format!(
            "«{}» está montado: {}",
            p.instruments[index].name,
            used.join(", ")
        )));
    }
    Ok(Edit::Instrument {
        index,
        from: Some(Box::new(p.instruments[index].clone())),
        to: None,
    })
}

/// En una tubería: el número del tag sale del equipo aguas arriba (se cambia después con
/// `SetSensor`, por ejemplo al número del lazo).
pub(super) fn add_sensor_on_pipe(
    p: &Project,
    instrument_id: &ElementId,
    connection_id: &ElementId,
    at_pct: f64,
) -> Result<Edit, CommandError> {
    let c = p
        .connections
        .iter()
        .find(|c| &c.id == connection_id)
        .ok_or_else(|| CommandError::UnknownConnection(connection_id.clone()))?;
    if !(at_pct.is_finite() && (0.0..=100.0).contains(&at_pct)) {
        return Err(CommandError::InvalidParameter(
            "la posición en la tubería va de 0 a 100 %".into(),
        ));
    }
    let mut edit = add_sensor(p, instrument_id, &c.from.element_id)?;
    if let Edit::Mount { to: Some(s), .. } = &mut edit {
        s.pipe = Some(crate::sensor::PipeMount {
            connection_id: connection_id.clone(),
            at_pct,
        });
    }
    validated(p, edit)
}

/// El sensor nuevo toma del tipo su variable, rango, resolución y ruido (por la exactitud).
pub(super) fn add_sensor(
    p: &Project,
    instrument_id: &ElementId,
    equipment_id: &ElementId,
) -> Result<Edit, CommandError> {
    let ty = p.instrument(instrument_id).ok_or_else(|| {
        CommandError::InvalidParameter(format!(
            "el catálogo no tiene el instrumento {instrument_id}"
        ))
    })?;
    let e = p
        .equipment(equipment_id)
        .ok_or_else(|| CommandError::UnknownEquipment(equipment_id.clone()))?;
    let tag = isa::next_tag(
        &ty.letters(),
        &e.tag,
        p.sensors.iter().map(|s| s.tag.as_str()),
    );
    let sensor = Sensor {
        id: ElementId::new(tag.to_lowercase()),
        tag,
        kind: ty.variable,
        unit: ty.variable.unit(),
        equipment_id: equipment_id.clone(),
        instrument: Some(ty.id.clone()),
        range: ty.range,
        resolution: ty.resolution,
        offset: 0.0,
        gain: 1.0,
        period_s: crate::sensor::sim::default_period_s(ty.variable),
        noise: ty.noise(),
        alarms: Vec::new(),
        display: None,
        fault: None,
        location: Default::default(),
        pipe: None,
        calibration: None,
        sim: Default::default(),
    };
    validated(
        p,
        Edit::Mount {
            index: p.sensors.len(),
            from: None,
            to: Some(Box::new(sensor)),
        },
    )
}

/// Se rechaza si una regla, un interbloqueo o una secuencia lo usa (la validación lo detecta).
pub(super) fn remove_sensor(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let index = p
        .sensors
        .iter()
        .position(|s| &s.id == id)
        .ok_or_else(|| CommandError::UnknownSensor(id.clone()))?;
    validated(
        p,
        Edit::Mount {
            index,
            from: Some(Box::new(p.sensors[index].clone())),
            to: None,
        },
    )
    .map_err(|e| match e {
        CommandError::InvalidParameter(why) => CommandError::InvalidParameter(format!(
            "{} no se puede quitar porque algo lo usa ({why})",
            p.sensors[index].tag
        )),
        other => other,
    })
}

/// Un tag nuevo debe seguir ISA-5.1 con las letras de su instrumento.
pub(super) fn tag_problem(p: &Project, from: &Sensor, to: &Sensor) -> Option<String> {
    if from.tag == to.tag {
        return None;
    }
    let letters = p
        .instrument_of(to)
        .map_or_else(|| format!("{}T", to.kind.letter()), InstrumentType::letters);
    isa::tag_problem(&to.tag, &letters)
}
