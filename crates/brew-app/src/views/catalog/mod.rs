//! Catálogo del proyecto en dos partes que no se mezclan (ADR 0002): **Equipos**, lo que se
//! monta en el plano (recipientes, válvulas, bombas, equipos eléctricos…, por clase ISO 14224),
//! e **Instrumentos**, lo que mide (sensores por variable ISA-5.1, con su ficha IEC 61987).

mod component_form;
mod design_sheet;
mod equipment;
mod instrument_form;
mod instruments;
mod pick;

use brew_core::Plant;
pub use component_form::component_form;
use ely_gpui_component::buttons::{ToggleGroup, ToggleItem};
pub use instrument_form::instrument_form;

use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;

const TABS: [&str; 2] = ["Equipos", "Instrumentos"];

pub fn catalog(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let tabs = {
        let this = this.clone();
        TABS.iter()
            .fold(ToggleGroup::new("catalogo-parte"), |g, t| {
                g.item(ToggleItem::new(*t).label(*t))
            })
            .selected([TABS[usize::from(w.form.instruments_tab)]])
            .on_change(move |values, _, cx| {
                let on = values.first().is_some_and(|v| v.as_ref() == TABS[1]);
                this.update(cx, |w, cx| {
                    w.form.instruments_tab = on;
                    cx.notify();
                })
            })
    };
    let body = if w.form.instruments_tab {
        instruments::instruments(w, plant, this, cx).into_any_element()
    } else {
        equipment::equipment(w, plant, this, cx).into_any_element()
    };
    div()
        .id("catalogo")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .overflow_y_scroll()
        .child(tabs)
        .child(body)
}
