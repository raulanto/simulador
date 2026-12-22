//! Anclar un equipo a su recipiente o soltarlo. Al anclar sigue al recipiente (restricciones por
//! defecto); al soltar deja de seguirlo. Un solo paso de deshacer.

use super::Edit;
use super::style::unlocked;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::project::Project;

pub(super) fn anchor(
    p: &Project,
    id: &ElementId,
    host: Option<&ElementId>,
) -> Result<Edit, CommandError> {
    let e = unlocked(p, id)?;
    if let Some(h) = host {
        let hosted = p
            .equipment(h)
            .ok_or_else(|| CommandError::UnknownEquipment(h.clone()))?;
        if h == id || hosted.mounted_on.as_ref() == Some(id) {
            return Err(CommandError::InvalidParameter(
                "un equipo no se ancla a sí mismo ni a lo que lleva montado".into(),
            ));
        }
        if !e.kind.mountable() || !hosted.kind.can_host() {
            return Err(CommandError::InvalidParameter(format!(
                "{} no se ancla a {}: solo resistencias, extractores y difusores van en un recipiente",
                e.tag, hosted.tag
            )));
        }
    }
    let to = host.cloned();
    let constraints = to.as_ref().map(|_| e.constraints.unwrap_or_default());
    Ok(Edit::Batch {
        label: if to.is_some() { "Anclar" } else { "Desanclar" }.into(),
        edits: vec![
            Edit::Anchor {
                id: id.clone(),
                from: e.mounted_on.clone(),
                to,
            },
            Edit::Constraints {
                id: id.clone(),
                from: e.constraints,
                to: constraints,
            },
        ],
    })
}
