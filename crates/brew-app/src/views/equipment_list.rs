//! Lista de equipos con su estado.

use brew_core::Plant;
use ely_gpui_component::data_display::Badge;
use gpui::{
    InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

use crate::theme::state_tone;

pub fn equipment_list(plant: &Plant) -> impl IntoElement {
    div()
        .id("equipos")
        .flex()
        .flex_col()
        .gap_1()
        .overflow_y_scroll()
        .children(plant.project.equipment.iter().map(|e| {
            div()
                .flex()
                .gap_3()
                .items_center()
                .child(div().w(px(80.0)).child(e.tag.clone()))
                .child(div().w(px(160.0)).child(e.kind.label()))
                .child(Badge::new(e.state.label()).tone(state_tone(e.state)).dot())
        }))
}
