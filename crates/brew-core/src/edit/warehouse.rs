//! Almacenes y ubicaciones: alta, edición y baja con deshacer. Una ubicación que guarda un lote
//! o que aparece en un traspaso no se quita (la trazabilidad la necesita).

use super::Edit;
use super::params::validated;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::materials::Warehouse;
use crate::project::Project;

fn bad(msg: String) -> CommandError {
    CommandError::InvalidParameter(msg)
}

/// Lo que se quitaría de lo que algo usa al pasar de `from` a `to`.
fn drops_used(p: &Project, from: Option<&Warehouse>, to: Option<&Warehouse>) -> Option<String> {
    let used = p.inventory.used_locations();
    from?
        .locations
        .iter()
        .filter(|l| used.contains(&l.id))
        .find(|l| to.is_none_or(|t| !t.locations.iter().any(|x| x.id == l.id)))
        .map(|l| l.code.clone())
}

pub(super) fn set_warehouse(p: &Project, w: &Warehouse) -> Result<Edit, CommandError> {
    let list = &p.inventory.warehouses;
    let at = list.iter().position(|x| x.id == w.id);
    let from = at.map(|i| &list[i]);
    if let Some(code) = drops_used(p, from, Some(w)) {
        return Err(bad(format!(
            "la ubicación {code} tiene lotes o traspasos: no se quita"
        )));
    }
    validated(
        p,
        Edit::Warehouse {
            index: at.unwrap_or(list.len()),
            from: from.map(|x| Box::new(x.clone())),
            to: Some(Box::new(w.clone())),
        },
    )
}

pub(super) fn remove_warehouse(p: &Project, id: &ElementId) -> Result<Edit, CommandError> {
    let list = &p.inventory.warehouses;
    let index = list
        .iter()
        .position(|w| &w.id == id)
        .ok_or_else(|| bad(format!("no hay almacén {id}")))?;
    if let Some(code) = drops_used(p, Some(&list[index]), None) {
        return Err(bad(format!(
            "la ubicación {code} tiene lotes o traspasos: no se quita"
        )));
    }
    Ok(Edit::Warehouse {
        index,
        from: Some(Box::new(list[index].clone())),
        to: None,
    })
}
