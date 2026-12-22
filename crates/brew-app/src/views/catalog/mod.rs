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
use ely_gpui_component::buttons::{Button, ButtonVariant, ToggleGroup, ToggleItem};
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
    let this2 = this.clone();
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
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("catalogo-clases-tuberia", "Especificaciones de tubería")
                        .variant(ButtonVariant::Outline)
                        .on_click(crate::views::act_cx(&this2, |w, cx| w.open_class(None, cx))),
                )
                .child(
                    Button::new("catalogo-lista-cargas", "Lista de cargas eléctricas")
                        .variant(ButtonVariant::Ghost)
                        .on_click(crate::views::act(&this2, |w| {
                            w.open_sheet(crate::app::store_form::Sheet::LoadList)
                        })),
                )
                .child(
                    Button::new("catalogo-lista-lineas", "Lista de líneas")
                        .variant(ButtonVariant::Ghost)
                        .on_click(crate::views::act(&this2, |w| {
                            w.open_sheet(crate::app::store_form::Sheet::LineList)
                        })),
                ),
        )
        .child(body)
}
