//! «Unir con la siguiente»: junta esta línea con una que sale del equipo al que llega, en una
//! sola línea con la especificación de esta (`EditCommand::JoinPipes`, con deshacer).

use brew_core::{Connection, EditCommand, Plant};
use gpui::{AnyElement, Entity, IntoElement};

use crate::app::PlantWindow;

pub fn join_menu(
    c: &Connection,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
) -> AnyElement {
    let p = &plant.project;
    let next: Vec<_> = p
        .connections
        .iter()
        .filter(|o| o.id != c.id && o.from.element_id == c.to.element_id)
        .map(|o| {
            let name = p.designation(o).unwrap_or_else(|| o.id.0.clone());
            (o.id.clone(), name)
        })
        .collect();
    let label = if next.is_empty() {
        "Sin línea que siga para unir"
    } else {
        "Unir con la siguiente…"
    };
    let first = c.id.clone();
    crate::views::rules::menu(
        format!("unir-tub-{}", c.id),
        label,
        next,
        can,
        this,
        move |w, id, _| {
            w.edit(EditCommand::JoinPipes {
                connection_id: first.clone(),
                next: id,
            })
        },
    )
    .into_any_element()
}
