//! Pestaña «Conexiones»: tuberías que entran o salen del equipo, con su aspecto y su botón
//! para quitarlas.

use brew_core::{EditCommand, Equipment, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{act, pipe_style};

/// Tuberías que entran o salen del equipo, cada una con su botón para quitarla.
pub fn connections(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    plant
        .project
        .connections
        .iter()
        .filter(|c| c.from.element_id == e.id || c.to.element_id == e.id)
        .map(|c| {
            let id = c.id.clone();
            div()
                .flex()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_x_2()
                .text_sm()
                .child(format!(
                    "{}.{} → {}.{}",
                    c.from.element_id, c.from.port_id, c.to.element_id, c.to.port_id
                ))
                .child(
                    Button::new(format!("desconectar-{}", c.id), "Quitar")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act(this, move |w| {
                            w.edit(EditCommand::Disconnect {
                                connection_id: id.clone(),
                            })
                        })),
                )
                .child(pipe_style(c, this, cx))
                .into_any_element()
        })
        .collect()
}
