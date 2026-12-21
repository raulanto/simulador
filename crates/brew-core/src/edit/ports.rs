//! DN propio de cada puerto de un equipo (la brida o el clamp de la boquilla). Si la línea que
//! llega tiene otro DN, la validación pide una reducción (`piping::reducer`).

use super::Edit;
use super::style::unlocked;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::project::Project;

pub(super) fn set_port_dn(
    p: &Project,
    id: &ElementId,
    port_id: &str,
    dn: Option<u16>,
) -> Result<Edit, CommandError> {
    let e = unlocked(p, id)?;
    if dn == Some(0) {
        return Err(CommandError::InvalidParameter(
            "el DN debe ser mayor que 0".into(),
        ));
    }
    let mut to = e.ports.clone();
    let port = to
        .iter_mut()
        .find(|q| q.id == port_id)
        .ok_or_else(|| CommandError::UnknownPort(id.clone(), port_id.to_string()))?;
    port.dn = dn;
    Ok(Edit::Ports {
        id: id.clone(),
        from: e.ports.clone(),
        to,
    })
}
