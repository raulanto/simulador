//! Unir dos líneas seguidas en una: la que llega a un equipo y la que sale de él pasan a ser
//! una sola línea, con la especificación de la primera y los quiebres de las dos. Es lo
//! contrario de insertar un equipo partiendo la línea; el equipo del medio se queda en el plano.

use super::Edit;
use super::params::validated;
use crate::command::CommandError;
use crate::id::ElementId;
use crate::project::Project;

pub(super) fn join(
    p: &Project,
    first: &ElementId,
    second: &ElementId,
) -> Result<Edit, CommandError> {
    let find = |id: &ElementId| {
        p.connections
            .iter()
            .position(|c| &c.id == id)
            .ok_or_else(|| CommandError::UnknownConnection(id.clone()))
    };
    let (i1, i2) = (find(first)?, find(second)?);
    let (a, b) = (p.connections[i1].clone(), p.connections[i2].clone());
    if i1 == i2 || a.to.element_id != b.from.element_id {
        return Err(CommandError::InvalidParameter(
            "la segunda línea debe salir del equipo al que llega la primera".into(),
        ));
    }
    let mut merged = a.clone();
    merged.to = b.to.clone();
    if let (Some(s), Some(t)) = (merged.spec.as_mut(), b.spec.as_ref()) {
        s.waypoints.extend(t.waypoints.iter().copied());
    }
    let i1_after = if i2 < i1 { i1 - 1 } else { i1 };
    validated(
        p,
        Edit::Batch {
            label: format!("Unir {} y {}", a.id, b.id),
            edits: vec![
                Edit::Disconnect {
                    index: i2,
                    connection: b,
                },
                Edit::Disconnect {
                    index: i1_after,
                    connection: a,
                },
                Edit::Connect {
                    index: i1_after,
                    connection: merged,
                },
            ],
        },
    )
}
