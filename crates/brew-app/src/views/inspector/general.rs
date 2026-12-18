//! Pestaña «General»: tipo, posición, tamaño, potencia y los botones de ancho y alto.

use brew_core::{Equipment, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::scale::format_length;
use crate::views::act;

fn row(label: &'static str, value: String, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .justify_between()
        .gap_2()
        .text_sm()
        .child(div().text_color(cx.theme().colors.fg_muted).child(label))
        .child(value)
}

pub fn general(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(row("Tipo", e.kind.label().into(), cx))
        .child(row(
            "Posición",
            format!("{:.0}, {:.0} mm", e.position.x, e.position.y),
            cx,
        ))
        .child(row(
            "Tamaño",
            format!(
                "{} × {}",
                format_length(e.size.width),
                format_length(e.size.height)
            ),
            cx,
        ))
        .child(row(
            "Potencia",
            e.power_w.map_or("—".into(), |p| format!("{p:.0} W")),
            cx,
        ))
        .child(resize_buttons(e, plant.grid().step_mm, this))
}

fn resize_buttons(e: &Equipment, step: f64, this: &Entity<PlantWindow>) -> impl IntoElement {
    let button = |key: &'static str, label: &'static str, dw: f64, dh: f64| {
        let (id, size) = (e.id.clone(), e.size);
        Button::new(key, label)
            .variant(ButtonVariant::Secondary)
            .on_click(act(this, move |w| w.resize_by(id.clone(), size, dw, dh)))
    };
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .child(button("ancho-menos", "Ancho −", -step, 0.0))
        .child(button("ancho-mas", "Ancho +", step, 0.0))
        .child(button("alto-menos", "Alto −", 0.0, -step))
        .child(button("alto-mas", "Alto +", 0.0, step))
}
