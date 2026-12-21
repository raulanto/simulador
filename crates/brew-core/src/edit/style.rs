//! Planea los cambios de diseño: marco exacto, aspecto, nombre, restricciones, orden de capas,
//! duplicar y lotes. Lo montado con restricciones sigue a su recipiente.

use super::{Edit, Frame, Placed, plan};
use crate::command::{CommandError, EditCommand};
use crate::equipment::{Equipment, EquipmentState};
use crate::id::ElementId;
use crate::layout::{CatalogEntry, Grid, catalog::next_tag};
use crate::project::Project;
use crate::style::{Constraints, PipeStyle, Style};
use crate::units::PositionMm;

pub(super) fn find<'a>(p: &'a Project, id: &ElementId) -> Result<&'a Equipment, CommandError> {
    p.equipment(id)
        .ok_or_else(|| CommandError::UnknownEquipment(id.clone()))
}

/// El equipo, si no está bloqueado: lo bloqueado no se mueve, no cambia de tamaño ni se borra.
pub(super) fn unlocked<'a>(p: &'a Project, id: &ElementId) -> Result<&'a Equipment, CommandError> {
    let e = find(p, id)?;
    if e.style.locked || p.in_locked_area(e) {
        return Err(CommandError::Locked(e.tag.clone()));
    }
    Ok(e)
}

/// Agrega al cambio de un recipiente lo que lleva montado con restricciones.
pub(super) fn with_followers(
    p: &Project,
    id: &ElementId,
    before: Frame,
    after: Frame,
    main: Edit,
) -> Edit {
    let mut edits = vec![main];
    edits.extend(
        p.equipment
            .iter()
            .filter(|e| e.mounted_on.as_ref() == Some(id))
            .filter_map(|e| {
                let c = e.constraints?;
                let from = (e.position, e.size);
                let to = c.placed(from, before, after);
                (to != from).then(|| Edit::Frame {
                    id: e.id.clone(),
                    from,
                    to,
                })
            }),
    );
    if edits.len() == 1 {
        edits.remove(0)
    } else {
        Edit::Batch {
            label: "Recipiente con lo montado".into(),
            edits,
        }
    }
}

pub(super) fn set_frame(p: &Project, id: &ElementId, to: Frame) -> Result<Edit, CommandError> {
    let e = unlocked(p, id)?;
    let (pos, size) = to;
    let finite = [pos.x, pos.y, size.width, size.height]
        .iter()
        .all(|v| v.is_finite());
    if !finite || size.width <= 0.0 || size.height <= 0.0 {
        return Err(CommandError::InvalidFrame);
    }
    let from = (e.position, e.size);
    // + 0.0 evita guardar -0 en el archivo.
    let to = (
        PositionMm {
            x: pos.x + 0.0,
            y: pos.y + 0.0,
        },
        size,
    );
    Ok(with_followers(
        p,
        id,
        from,
        to,
        Edit::Frame {
            id: id.clone(),
            from,
            to,
        },
    ))
}

fn set_style(p: &Project, id: &ElementId, style: &Style) -> Result<Edit, CommandError> {
    let e = find(p, id)?;
    style.check().map_err(CommandError::InvalidStyle)?;
    Ok(Edit::Style {
        id: id.clone(),
        from: Box::new(e.style.clone()),
        to: Box::new(style.clone()),
    })
}

fn rename(p: &Project, id: &ElementId, tag: &str) -> Result<Edit, CommandError> {
    let e = find(p, id)?;
    let tag = tag.trim();
    let taken = p
        .equipment
        .iter()
        .any(|o| &o.id != id && o.tag.eq_ignore_ascii_case(tag));
    if tag.is_empty() || taken {
        return Err(CommandError::InvalidTag(tag.to_string()));
    }
    Ok(Edit::Rename {
        id: id.clone(),
        from: e.tag.clone(),
        to: tag.to_string(),
    })
}

fn set_constraints(
    p: &Project,
    id: &ElementId,
    to: Option<Constraints>,
) -> Result<Edit, CommandError> {
    let e = find(p, id)?;
    Ok(Edit::Constraints {
        id: id.clone(),
        from: e.constraints,
        to,
    })
}

fn set_pipe_style(p: &Project, id: &ElementId, style: &PipeStyle) -> Result<Edit, CommandError> {
    let c = p
        .connections
        .iter()
        .find(|c| &c.id == id)
        .ok_or_else(|| CommandError::UnknownConnection(id.clone()))?;
    style.check().map_err(CommandError::InvalidStyle)?;
    Ok(Edit::PipeStyle {
        id: id.clone(),
        from: c.style.clone(),
        to: style.clone(),
    })
}

fn restack(p: &Project, order: &[ElementId]) -> Result<Edit, CommandError> {
    let from: Vec<ElementId> = p.equipment.iter().map(|e| e.id.clone()).collect();
    let mut a = from.clone();
    let mut b = order.to_vec();
    a.sort_by(|x, y| x.0.cmp(&y.0));
    b.sort_by(|x, y| x.0.cmp(&y.0));
    if a != b {
        return Err(CommandError::InvalidOrder);
    }
    Ok(Edit::Restack {
        from,
        to: order.to_vec(),
    })
}

fn duplicate(p: &Project, id: &ElementId, offset: PositionMm) -> Result<Edit, CommandError> {
    let e = find(p, id)?;
    let prefix = p
        .component_of(e)
        .map_or(CatalogEntry::of(e.kind).prefix, |t| t.prefix.as_str());
    let tag = next_tag(p, prefix);
    let mut copy = e.clone();
    copy.id = ElementId::new(tag.to_lowercase());
    if p.equipment(&copy.id).is_some() {
        copy.id = ElementId::new(format!("{}-copia-{}", e.id, p.equipment.len()));
    }
    copy.tag = tag;
    copy.position = PositionMm {
        x: e.position.x + offset.x,
        y: e.position.y + offset.y,
    };
    copy.state = EquipmentState::Off;
    copy.mounted_on = None;
    copy.constraints = None;
    copy.style.locked = false;
    Ok(Edit::Add(Placed {
        index: p.equipment.len(),
        equipment: copy,
        sensors: vec![],
        connections: vec![],
    }))
}

/// Cada comando se planea sobre el proyecto ya cambiado por los anteriores.
fn batch(
    p: &Project,
    grid: Grid,
    label: &str,
    commands: &[EditCommand],
) -> Result<Edit, CommandError> {
    if commands.is_empty() {
        return Err(CommandError::EmptyBatch);
    }
    let mut scratch = p.clone();
    let mut edits = Vec::with_capacity(commands.len());
    for command in commands {
        let edit = plan(command, &scratch, grid)?;
        edit.apply(&mut scratch);
        edits.push(edit);
    }
    Ok(Edit::Batch {
        label: label.to_string(),
        edits,
    })
}

/// Los comandos de diseño; `None` si `command` es de otro tipo.
pub(super) fn plan_design(
    command: &EditCommand,
    p: &Project,
    grid: Grid,
) -> Option<Result<Edit, CommandError>> {
    Some(match command {
        EditCommand::SetFrame {
            equipment_id,
            position,
            size,
        } => set_frame(p, equipment_id, (*position, *size)),
        EditCommand::SetStyle {
            equipment_id,
            style,
        } => set_style(p, equipment_id, style),
        EditCommand::Rename { equipment_id, tag } => rename(p, equipment_id, tag),
        EditCommand::SetConstraints {
            equipment_id,
            constraints,
        } => set_constraints(p, equipment_id, *constraints),
        EditCommand::SetPipeStyle {
            connection_id,
            style,
        } => set_pipe_style(p, connection_id, style),
        EditCommand::Restack { order } => restack(p, order),
        EditCommand::Duplicate {
            equipment_id,
            offset,
        } => duplicate(p, equipment_id, *offset),
        EditCommand::Batch { label, commands } => batch(p, grid, label, commands),
        _ => return None,
    })
}
