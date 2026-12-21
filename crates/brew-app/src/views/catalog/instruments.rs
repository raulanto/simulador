//! Instrumentos del catálogo, agrupados por la variable que miden. Un clic abre su ficha técnica
//! en la pestaña de alta (`instrument_form.rs`), igual que «Nuevo instrumento».

use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::pick::list;
use crate::app::PlantWindow;
use crate::views::act_cx;

pub fn instruments(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Button::new("inst-nuevo", "Nuevo instrumento")
                .icon(IconName::Plus)
                .variant(ButtonVariant::Outline)
                .full_width()
                .disabled(!can_edit)
                .on_click(act_cx(&this, |w, cx| w.open_instrument(None, cx))),
        )
        .children(list(w, plant, &this, cx))
}
