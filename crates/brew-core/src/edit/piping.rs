//! Planes de las tuberías: especificación de una línea, clases de tubería y partir una línea
//! para insertar un equipo. La especificación nueva de una conexión sale de sus puertos.

use super::Edit;
use super::params::validated;
use crate::command::CommandError;
use crate::connection::{Connection, PortKind, PortRef};
use crate::id::ElementId;
use crate::piping::{PipeClass, PipeSpec, Service, check};
use crate::project::Project;

fn kind(p: &Project, id: &ElementId) -> Option<crate::EquipmentKind> {
    p.equipment(id).map(|e| e.kind)
}

/// Un equipo sin entradas conectadas es una toma.
fn is_supply(p: &Project, id: &ElementId) -> bool {
    kind(p, id) == Some(crate::EquipmentKind::Valve)
        && !p.connections.iter().any(|c| &c.to.element_id == id)
}

/// El siguiente número libre de un servicio.
pub(crate) fn next_number(p: &Project, service: Service) -> u32 {
    p.connections
        .iter()
        .filter_map(|c| c.spec.as_ref())
        .filter(|s| s.service == service)
        .map(|s| s.number)
        .max()
        .unwrap_or(0)
        + 1
}

/// Especificación de una conexión nueva; ninguna en una señal.
pub(super) fn new_spec(
    p: &Project,
    from: &PortRef,
    to: &PortRef,
    port: PortKind,
) -> Option<PipeSpec> {
    if port != PortKind::Fluid {
        return None;
    }
    let service = Service::guess(
        (&from.port_id, &to.port_id),
        (kind(p, &from.element_id), kind(p, &to.element_id)),
        is_supply(p, &from.element_id),
    );
    let mut spec = PipeSpec::for_service(service);
    spec.number = next_number(p, service);
    if p.pipe_class(&spec.class_id).is_none() {
        // Proyecto sin esa clase base: la primera que tenga.
        if let Some(c) = p.pipe_classes.first() {
            spec.class_id = c.id.clone();
        }
    }
    Some(spec)
}

fn connection<'a>(p: &'a Project, id: &ElementId) -> Result<&'a Connection, CommandError> {
    p.connections
        .iter()
        .find(|c| &c.id == id)
        .ok_or_else(|| CommandError::UnknownConnection(id.clone()))
}

pub(super) fn set_spec(p: &Project, id: &ElementId, spec: &PipeSpec) -> Result<Edit, CommandError> {
    let c = connection(p, id)?;
    if let Some((field, text)) = check::spec_errors(p, spec).into_iter().next() {
        return Err(CommandError::InvalidParameter(format!("{field}: {text}")));
    }
    let to_name = spec.designation(p.pipe_class(&spec.class_id));
    let taken = p
        .connections
        .iter()
        .any(|o| &o.id != id && o.spec.is_some() && p.designation(o).as_deref() == Some(&to_name));
    if taken {
        return Err(CommandError::InvalidParameter(format!(
            "la designación {to_name} ya existe"
        )));
    }
    Ok(Edit::PipeSpec {
        id: id.clone(),
        from: c.spec.clone().map(Box::new),
        to: Some(Box::new(spec.clone())),
    })
}

pub(super) fn set_class(p: &Project, class: &PipeClass) -> Result<Edit, CommandError> {
    if let Some((field, text)) = class.problems().into_iter().next() {
        return Err(CommandError::InvalidParameter(format!("{field}: {text}")));
    }
    let at = p.pipe_classes.iter().position(|c| c.id == class.id);
    if p.pipe_classes
        .iter()
        .any(|c| c.id != class.id && c.code == class.code)
    {
        return Err(CommandError::InvalidParameter(format!(
            "ya hay una clase con el código {}",
            class.code
        )));
    }
    validated(
        p,
        Edit::PipeClass {
            index: at.unwrap_or(p.pipe_classes.len()),
            from: at.map(|i| Box::new(p.pipe_classes[i].clone())),
            to: Some(Box::new(class.clone())),
        },
    )
}

pub(super) fn remove_class(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let index = p
        .pipe_classes
        .iter()
        .position(|c| &c.id == id)
        .ok_or_else(|| CommandError::InvalidParameter(format!("no hay clase {id}")))?;
    if let Some(c) = p
        .connections
        .iter()
        .find(|c| c.spec.as_ref().is_some_and(|s| &s.class_id == id))
    {
        return Err(CommandError::InvalidParameter(format!(
            "la línea {} usa la clase",
            c.id
        )));
    }
    Ok(Edit::PipeClass {
        index,
        from: Some(Box::new(p.pipe_classes[index].clone())),
        to: None,
    })
}

/// Parte `A → B` en `A → equipo` (conserva el id y los sensores) y `equipo → B` (línea nueva
/// con la misma especificación y el número siguiente). El equipo debe estar libre y tener
/// una entrada y una salida de fluido.
pub(super) fn split(p: &Project, id: &ElementId, by: &ElementId) -> Result<Edit, CommandError> {
    let c = connection(p, id)?.clone();
    let e = p
        .equipment(by)
        .ok_or_else(|| CommandError::UnknownEquipment(by.clone()))?;
    if p.connections.iter().any(|o| super::touches(o, by)) {
        return Err(CommandError::InvalidParameter(format!(
            "{} ya tiene tuberías conectadas",
            e.tag
        )));
    }
    let fluid = |dir| {
        e.ports
            .iter()
            .find(|x| x.kind == PortKind::Fluid && x.direction == dir)
            .map(|x| x.id.clone())
    };
    let (Some(input), Some(output)) = (
        fluid(crate::PortDirection::In),
        fluid(crate::PortDirection::Out),
    ) else {
        return Err(CommandError::IncompatiblePorts);
    };
    let index = p.connections.iter().position(|o| o.id == c.id).unwrap_or(0);
    let mut first = c.clone();
    first.to = PortRef {
        element_id: by.clone(),
        port_id: input,
    };
    first.spec.iter_mut().for_each(|s| s.waypoints.clear());
    let mut second = c.clone();
    second.id = super::plan::next_connection_id(p);
    second.from = PortRef {
        element_id: by.clone(),
        port_id: output,
    };
    second.fault = None;
    if let Some(s) = second.spec.as_mut() {
        s.waypoints.clear();
        s.number = next_number(p, s.service);
    }
    let last = p.connections.len() - 1;
    validated(
        p,
        Edit::Batch {
            label: format!("Insertar {} en {}", e.tag, c.id),
            edits: vec![
                Edit::Disconnect {
                    index,
                    connection: c,
                },
                Edit::Connect {
                    index,
                    connection: first,
                },
                Edit::Connect {
                    index: last + 1,
                    connection: second,
                },
            ],
        },
    )
}
