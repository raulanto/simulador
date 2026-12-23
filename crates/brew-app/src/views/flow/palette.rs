//! Paleta de nodos en dos familias, diagrama de flujo (ISO 5807) y módulos estilo Arena. Cada
//! botón lleva la forma en miniatura, y la leyenda dice para qué sirve.

use brew_core::StepKind;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::Icon,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, canvas, div, prelude::FluentBuilder, px,
};

use super::{on, shapes};
use crate::app::sequence_window::SequenceWindow;

fn swatch(kind: StepKind, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let (ink, bg) = (colors.hue(shapes::hue(Some(kind)), "paleta"), colors.bg);
    let (w, h) = shapes::size(Some(kind));
    // Miniatura con las proporciones del nodo, dentro de 36 × 22 px.
    let k = (34.0 / w).min(20.0 / h);
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (mw, mh) = (w * k, h * k);
            let fig = shapes::figure(Some(kind), (36.0 - mw) / 2.0, (22.0 - mh) / 2.0, mw, mh);
            shapes::paint(&fig, b, bg, ink, 1.2, window);
        },
    )
    .w(px(36.0))
    .h(px(22.0))
    .flex_none()
}

fn item(
    kind: StepKind,
    locked: bool,
    legend: bool,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let add = this.clone();
    div()
        .id(format!("agregar-{kind:?}"))
        .flex()
        .items_center()
        .gap_2()
        .px_1()
        .py(px(3.0))
        .rounded_md()
        .when(!locked, |d| {
            d.cursor_pointer()
                .hover(|s| s.bg(colors.surface))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    add.update(cx, |w, cx| {
                        w.add_node(kind, cx);
                        cx.notify();
                    })
                })
        })
        .when(locked, |d| d.opacity(0.5))
        .child(swatch(kind, cx))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_sm()
                        .child(
                            Icon::new(shapes::icon(kind))
                                .size(ely_gpui_component::theme::IconSize::Xs),
                        )
                        .child(kind.label()),
                )
                .when(legend, |d| {
                    d.child(
                        div()
                            .text_xs()
                            .text_color(colors.fg_muted)
                            .child(shapes::meaning(kind)),
                    )
                }),
        )
}

fn title(text: &'static str) -> impl IntoElement {
    div()
        .pt_2()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(text)
}

pub fn palette(
    w: &SequenceWindow,
    project: &brew_core::Project,
    locked: bool,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let (map, legend) = (w.show_map, w.show_legend);
    // Las formas de un módulo apagado no se ofrecen (ADR 0016); las ya puestas siguen.
    let offered =
        |k: &StepKind| brew_core::modules::owner_of_step(*k).is_none_or(|m| project.module_on(m));
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w_56()
        .border_r_1()
        .border_color(colors.border)
        .child(
            div()
                .id("paleta")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p_2()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(title("Diagrama de flujo (ISO 5807)"))
                .children(
                    StepKind::ISO
                        .into_iter()
                        .filter(offered)
                        .map(|k| item(k, locked, legend, this, cx)),
                )
                .child(title("Módulos de simulación (estilo Arena)"))
                .children(
                    StepKind::ARENA
                        .into_iter()
                        .filter(offered)
                        .map(|k| item(k, locked, legend, this, cx)),
                )
                .child(
                    div()
                        .pt_2()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child("Un clic agrega el nodo después del elegido. Arrastra el punto verde (Sí) o el rojo (No) hasta otro nodo para conectarlos; suéltalo en Fin o en vacío para terminar ahí. Supr borra el nodo, Ctrl+Z deshace. Inicio y Fin son terminales (óvalo). En marcha, los puntos son entidades y los cuadritos lotes de material."),
                ),
        )
        .child(
            div()
                .flex()
                .gap_1()
                .p_1()
                .border_t_1()
                .border_color(colors.border)
                .child(
                    Button::new("ver-leyenda", if legend { "Ocultar leyenda" } else { "Leyenda" })
                        .variant(ButtonVariant::Ghost)
                        .on_click(on(this, |w, _| w.show_legend = !w.show_legend)),
                )
                .child(
                    Button::new("ver-mapa", if map { "Ocultar minimapa" } else { "Minimapa" })
                        .variant(ButtonVariant::Ghost)
                        .on_click(on(this, |w, _| w.show_map = !w.show_map)),
                ),
        )
}
