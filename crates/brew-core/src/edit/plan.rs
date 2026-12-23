//! Valida un comando de edición contra el proyecto y lo convierte en un `Edit`.

use super::style::{plan_design, unlocked, with_followers};
use super::{Edit, Placed, touches};
use crate::command::{CommandError, EditCommand};
use crate::connection::{Connection, Port, PortRef};
use crate::equipment::{Equipment, EquipmentState};
use crate::id::ElementId;
use crate::layout::{Grid, new_equipment};
use crate::project::Project;
use crate::sequence::Sequence;

fn equipment<'a>(p: &'a Project, id: &ElementId) -> Result<&'a Equipment, CommandError> {
    p.equipment(id)
        .ok_or_else(|| CommandError::UnknownEquipment(id.clone()))
}

fn port<'a>(p: &'a Project, r: &PortRef) -> Result<&'a Port, CommandError> {
    equipment(p, &r.element_id)?
        .ports
        .iter()
        .find(|port| port.id == r.port_id)
        .ok_or_else(|| CommandError::UnknownPort(r.element_id.clone(), r.port_id.clone()))
}

/// Id libre para una conexión nueva: `l-001`, `l-002`…
pub(super) fn next_connection_id(p: &Project) -> ElementId {
    (1..)
        .map(|n| ElementId::new(format!("l-{n:03}")))
        .find(|id| p.connections.iter().all(|c| &c.id != id))
        .unwrap_or_else(|| ElementId::new("l-nueva"))
}

pub(crate) fn plan(command: &EditCommand, p: &Project, grid: Grid) -> Result<Edit, CommandError> {
    if let Some(edit) = plan_design(command, p, grid) {
        return edit;
    }
    if let Some(edit) = super::drawing::plan_drawing(command, p) {
        return edit;
    }
    if let Some(edit) = super::electrical::plan_electrical(command, p) {
        return edit;
    }
    if let Some(edit) = super::experiment::plan_experiments(command, p) {
        return edit;
    }
    if let Some(edit) = super::formula::plan_formulas(command, p) {
        return edit;
    }
    if let EditCommand::SetCosts { costs } = command {
        // Lo que no se puede leer no se guarda; una fórmula que falla al correr vale cero.
        if let Some(why) = crate::cost::problems(p, costs).into_iter().next() {
            return Err(CommandError::InvalidParameter(why));
        }
        return Ok(Edit::Costs {
            from: Box::new(p.costs.clone()),
            to: costs.clone(),
        });
    }
    if let EditCommand::SetManufacturing { manufacturing } = command {
        if let Some(why) = crate::manufacturing::problems(p, manufacturing)
            .into_iter()
            .next()
        {
            return Err(CommandError::InvalidParameter(why));
        }
        return Ok(Edit::Manufacturing {
            from: Box::new(p.manufacturing.clone()),
            to: manufacturing.clone(),
        });
    }
    if let EditCommand::SetPackaging { packaging } = command {
        if let Some(why) = crate::packaging::problems(p, packaging).into_iter().next() {
            return Err(CommandError::InvalidParameter(why));
        }
        return Ok(Edit::Packaging {
            from: Box::new(p.packaging.clone()),
            to: packaging.clone(),
        });
    }
    if let EditCommand::SetTransport { transport } = command {
        if let Some(why) = crate::transport::problems(p, transport).into_iter().next() {
            return Err(CommandError::InvalidParameter(why));
        }
        return Ok(Edit::Transport {
            from: Box::new(p.transport.clone()),
            to: transport.clone(),
        });
    }
    if let EditCommand::SetModules { modules } = command {
        if let Some(why) = crate::modules::problems(modules).into_iter().next() {
            return Err(CommandError::InvalidParameter(why));
        }
        return Ok(Edit::Modules {
            from: p.modules.clone(),
            to: Some(modules.clone()),
        });
    }
    if let EditCommand::SetReplenishment { supply } = command {
        if let Some(why) = crate::supply::problems(p, supply).into_iter().next() {
            return Err(CommandError::InvalidParameter(why));
        }
        return Ok(Edit::Supply {
            from: Box::new(p.supply.clone()),
            to: supply.clone(),
        });
    }
    match command {
        EditCommand::AddEquipment {
            component_id,
            position,
        } => {
            let ty = p.component(component_id).ok_or_else(|| {
                CommandError::InvalidParameter(format!(
                    "el catálogo no tiene el tipo {component_id}"
                ))
            })?;
            Ok(Edit::Add(Placed {
                index: p.equipment.len(),
                equipment: new_equipment(p, ty, grid.snap_position(*position)),
                sensors: vec![],
                connections: vec![],
            }))
        }
        EditCommand::PlaceSymbol { key, position } => {
            super::place::place_symbol(p, key, *position, grid)
        }
        EditCommand::SetProjectInfo { name, settings } => {
            super::params::set_info(p, name, settings)
        }
        EditCommand::SetComponentType { component } => super::params::set_component(p, component),
        EditCommand::SetInstrumentType { instrument } => {
            super::sensor::set_instrument(p, instrument)
        }
        EditCommand::RemoveInstrumentType { instrument_id } => {
            super::sensor::remove_instrument(p, instrument_id)
        }
        EditCommand::AddSensor {
            instrument_id,
            equipment_id,
        } => super::sensor::add_sensor(p, instrument_id, equipment_id),
        EditCommand::RemoveSensor { sensor_id } => super::sensor::remove_sensor(p, sensor_id),
        EditCommand::AddSensorOnPipe {
            instrument_id,
            connection_id,
            at_pct,
        } => super::sensor::add_sensor_on_pipe(p, instrument_id, connection_id, *at_pct),
        EditCommand::SetAlarms { sensor_id, alarms } => {
            super::rules::set_alarms(p, sensor_id, alarms)
        }
        EditCommand::SetInterlock { interlock } => super::rules::set_interlock(p, interlock),
        EditCommand::RemoveInterlock { interlock_id } => {
            super::rules::remove_interlock(p, interlock_id)
        }
        EditCommand::RemoveComponentType { component_id } => {
            super::params::remove_component(p, component_id)
        }
        EditCommand::RemoveEquipment { equipment_id: id } => remove(p, id),
        EditCommand::MoveEquipment {
            equipment_id: id,
            to,
        } => unlocked(p, id).map(|e| {
            let to = grid.snap_position(*to);
            let main = Edit::Move {
                id: id.clone(),
                from: e.position,
                to,
            };
            with_followers(p, id, (e.position, e.size), (to, e.size), main)
        }),
        EditCommand::ResizeEquipment {
            equipment_id: id,
            size,
        } => unlocked(p, id).map(|e| {
            let to = grid.snap_size(*size);
            let main = Edit::Resize {
                id: id.clone(),
                from: e.size,
                to,
            };
            with_followers(p, id, (e.position, e.size), (e.position, to), main)
        }),
        EditCommand::Connect { from, to } => connect(p, from, to),
        EditCommand::ConnectThrough {
            from,
            to,
            waypoints,
        } => connect(p, from, to).map(|mut edit| {
            if let Edit::Connect { connection, .. } = &mut edit
                && let Some(spec) = connection.spec.as_mut()
            {
                spec.waypoints = waypoints.clone();
            }
            edit
        }),
        EditCommand::SetSequence { sequence } => set_sequence(p, sequence),
        EditCommand::RemoveSequence { sequence_id } => {
            super::params::remove_sequence(p, sequence_id)
        }
        EditCommand::SetSensor { sensor } => super::params::set_sensor(p, sensor),
        EditCommand::SetPower {
            equipment_id,
            power_w,
        } => super::params::set_power(p, equipment_id, *power_w),
        EditCommand::Disconnect { connection_id } => super::rules::disconnect(p, connection_id),
        EditCommand::SetPipeSpec {
            connection_id,
            spec,
        } => super::piping::set_spec(p, connection_id, spec),
        EditCommand::SetPipeClass { class } => super::piping::set_class(p, class),
        EditCommand::SetMaterialClass { class } => super::material_class::set_class(p, class),
        EditCommand::RemoveMaterialClass { class_id } => {
            super::material_class::remove_class(p, class_id)
        }
        EditCommand::AssignMaterialClass {
            material_id,
            class_id,
        } => super::material_class::assign(p, material_id, class_id.as_ref()),
        EditCommand::SetStages { defs, rules } => super::stages::set_stages(p, defs, rules),
        EditCommand::SetWarehouse { warehouse } => super::warehouse::set_warehouse(p, warehouse),
        EditCommand::RemoveWarehouse { warehouse_id } => {
            super::warehouse::remove_warehouse(p, warehouse_id)
        }
        EditCommand::RemovePipeClass { class_id } => super::piping::remove_class(p, class_id),
        EditCommand::SplitPipe {
            connection_id,
            equipment_id,
        } => super::piping::split(p, connection_id, equipment_id),
        EditCommand::JoinPipes {
            connection_id,
            next,
        } => super::join::join(p, connection_id, next),
        EditCommand::SetPortDn {
            equipment_id,
            port_id,
            dn,
        } => super::ports::set_port_dn(p, equipment_id, port_id, *dn),
        EditCommand::Anchor { equipment_id, host } => {
            super::anchor::anchor(p, equipment_id, host.as_ref())
        }
        // Los de diseño ya los atendió `plan_design`.
        _ => Err(CommandError::EmptyBatch),
    }
}

fn indexed<T: Clone>(v: &[T], keep: impl Fn(&T) -> bool) -> Vec<(usize, T)> {
    v.iter()
        .enumerate()
        .filter(|(_, x)| keep(x))
        .map(|(i, x)| (i, x.clone()))
        .collect()
}

fn remove(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let e = unlocked(p, id)?;
    if e.state == EquipmentState::On {
        return Err(CommandError::EquipmentRunning(id.clone()));
    }
    let index = p.equipment.iter().position(|e| &e.id == id).unwrap_or(0);
    // Los sensores de sus tuberías se van con ellas.
    let piped = |s: &crate::sensor::Sensor| {
        s.pipe.as_ref().is_some_and(|m| {
            p.connections
                .iter()
                .any(|c| c.id == m.connection_id && touches(c, id))
        })
    };
    Ok(Edit::Remove(Placed {
        index,
        equipment: e.clone(),
        sensors: indexed(&p.sensors, |s| &s.equipment_id == id || piped(s)),
        connections: indexed(&p.connections, |c| touches(c, id)),
    }))
}

fn connect(p: &Project, from: &PortRef, to: &PortRef) -> Result<Edit, CommandError> {
    let (out, input) = (port(p, from)?, port(p, to)?);
    if from.element_id == to.element_id || !out.can_feed(input) {
        return Err(CommandError::IncompatiblePorts);
    }
    if p.connections.iter().any(|c| &c.to == to) {
        return Err(CommandError::InputTaken(
            to.element_id.clone(),
            to.port_id.clone(),
        ));
    }
    Ok(Edit::Connect {
        index: p.connections.len(),
        connection: Connection {
            id: next_connection_id(p),
            from: from.clone(),
            to: to.clone(),
            style: Default::default(),
            spec: super::piping::new_spec(p, from, to, out.kind),
            fault: None,
        },
    })
}

fn set_sequence(p: &Project, sequence: &Sequence) -> Result<Edit, CommandError> {
    let index = p.sequences.iter().position(|s| s.id == sequence.id);
    let edit = Edit::Sequence {
        index: index.unwrap_or(p.sequences.len()),
        before: index.map(|i| p.sequences[i].clone()),
        after: Some(sequence.clone()),
    };
    // Las referencias de los pasos se validan con el proyecto ya cambiado.
    let mut check = p.clone();
    edit.apply(&mut check);
    check
        .validate()
        .map_err(|e| CommandError::InvalidSequence(e.to_string()))?;
    Ok(edit)
}
