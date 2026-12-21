//! Planes de las reglas: alarmas de un sensor, interbloqueos y quitar una tubería con sus
//! sensores. Todo se valida con el proyecto ya cambiado, así que no se borra lo que un
//! interbloqueo o una secuencia usa.

use super::Edit;
use super::params::validated;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::interlock::Interlock;
use crate::project::Project;
use crate::sensor::{Alarm, AlarmMode, alarm_check};

/// Las alarmas nuevas del sensor; el problema de la primera que falle, con su campo.
pub(super) fn set_alarms(
    p: &Project,
    sensor_id: &ElementId,
    alarms: &[Alarm],
) -> Result<Edit, CommandError> {
    let from = p
        .sensor(sensor_id)
        .ok_or_else(|| CommandError::UnknownSensor(sensor_id.clone()))?;
    if let Some(problem) = alarm_check::problems(from, alarms).first() {
        let code = alarms.get(problem.index).map_or("", |a| a.limit.code());
        return Err(CommandError::InvalidParameter(format!(
            "alarma {code}, {}: {}",
            problem.field, problem.text
        )));
    }
    let mut to = from.clone();
    to.alarms = alarms
        .iter()
        .cloned()
        .map(|mut a| {
            if a.mode == AlarmMode::InService {
                a.mode_reason.clear();
                a.mode_by = None;
            }
            a
        })
        .collect();
    validated(
        p,
        Edit::Sensor {
            from: Box::new(from.clone()),
            to: Box::new(to),
        },
    )
}

/// Id libre para un interbloqueo nuevo: `il-001`, `il-002`…
pub fn next_interlock_id(p: &Project) -> ElementId {
    (1..)
        .map(|n| ElementId::new(format!("il-{n:03}")))
        .find(|id| p.interlocks.iter().all(|i| &i.id != id))
        .unwrap_or_else(|| ElementId::new("il-nuevo"))
}

pub(super) fn set_interlock(p: &Project, il: &Interlock) -> Result<Edit, CommandError> {
    let mut il = il.clone();
    if il.id.0.trim().is_empty() {
        il.id = next_interlock_id(p);
    }
    if let Some((field, text)) = il.problems(p).into_iter().next() {
        return Err(CommandError::InvalidParameter(format!("{field}: {text}")));
    }
    let index = p.interlocks.iter().position(|i| i.id == il.id);
    validated(
        p,
        Edit::Interlock {
            index: index.unwrap_or(p.interlocks.len()),
            from: index.map(|i| Box::new(p.interlocks[i].clone())),
            to: Some(Box::new(il)),
        },
    )
}

pub(super) fn remove_interlock(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let index = p
        .interlocks
        .iter()
        .position(|i| &i.id == id)
        .ok_or_else(|| CommandError::UnknownInterlock(id.clone()))?;
    Ok(Edit::Interlock {
        index,
        from: Some(Box::new(p.interlocks[index].clone())),
        to: None,
    })
}

/// Quitar una tubería quita sus sensores; se rechaza si una regla los usa.
pub(super) fn disconnect(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let index = p
        .connections
        .iter()
        .position(|c| &c.id == id)
        .ok_or_else(|| CommandError::UnknownConnection(id.clone()))?;
    let cut = Edit::Disconnect {
        index,
        connection: p.connections[index].clone(),
    };
    let on_pipe: Vec<Edit> = p
        .sensors
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, s)| s.pipe.as_ref().is_some_and(|m| &m.connection_id == id))
        .map(|(i, s)| Edit::Mount {
            index: i,
            from: Some(Box::new(s.clone())),
            to: None,
        })
        .collect();
    if on_pipe.is_empty() {
        return Ok(cut);
    }
    let mut edits = on_pipe;
    edits.push(cut);
    validated(
        p,
        Edit::Batch {
            label: "Quitar tubería con sus sensores".into(),
            edits,
        },
    )
    .map_err(|e| match e {
        CommandError::InvalidParameter(why) => CommandError::InvalidParameter(format!(
            "la tubería tiene sensores que algo usa ({why})"
        )),
        other => other,
    })
}
