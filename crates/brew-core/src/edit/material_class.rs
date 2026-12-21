//! Clases de material: alta, edición y baja (si ningún material la usa) y la clase de cada
//! material, con deshacer.

use super::Edit;
use super::params::validated;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::materials::MaterialClass;
use crate::project::Project;

fn bad(msg: String) -> CommandError {
    CommandError::InvalidParameter(msg)
}

pub(super) fn set_class(p: &Project, class: &MaterialClass) -> Result<Edit, CommandError> {
    let list = &p.inventory.classes;
    let at = list.iter().position(|c| c.id == class.id);
    validated(
        p,
        Edit::MaterialClass {
            index: at.unwrap_or(list.len()),
            from: at.map(|i| Box::new(list[i].clone())),
            to: Some(Box::new(class.clone())),
        },
    )
}

pub(super) fn remove_class(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let list = &p.inventory.classes;
    let index = list
        .iter()
        .position(|c| &c.id == id)
        .ok_or_else(|| bad(format!("no hay clase de material {id}")))?;
    if let Some(m) = p
        .inventory
        .materials
        .iter()
        .find(|m| m.class.as_ref() == Some(id))
    {
        return Err(bad(format!("{} usa la clase", m.name)));
    }
    Ok(Edit::MaterialClass {
        index,
        from: Some(Box::new(list[index].clone())),
        to: None,
    })
}

pub(super) fn assign(
    p: &Project,
    material: &ElementId,
    class: Option<&ElementId>,
) -> Result<Edit, CommandError> {
    let m = p
        .inventory
        .material(material)
        .ok_or_else(|| bad(format!("material inexistente: {material}")))?;
    validated(
        p,
        Edit::ClassOf {
            material: material.clone(),
            from: m.class.clone(),
            to: class.cloned(),
        },
    )
}
