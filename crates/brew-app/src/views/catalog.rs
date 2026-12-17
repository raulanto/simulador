//! Catálogo de equipos: un clic agrega uno en el centro del plano.

use brew_core::CATALOG;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    typography::Heading,
};
use gpui::{Entity, IntoElement, ParentElement, Styled, div};

use super::act;
use crate::app::PlantWindow;

pub fn catalog(this: Entity<PlantWindow>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(Heading::h4("Catálogo"))
        .children(CATALOG.iter().map(|entry| {
            let kind = entry.kind;
            Button::new(
                format!("cat-{}", entry.prefix),
                format!("{} ({})", kind.label(), entry.prefix),
            )
            .variant(ButtonVariant::Ghost)
            .full_width()
            .on_click(act(&this, move |w| w.add_from_catalog(kind)))
        }))
}
