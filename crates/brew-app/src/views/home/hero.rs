//! Encabezado de bienvenida.

use ely_gpui_component::{theme::ActiveTheme, typography::Heading};
use gpui::{App, InteractiveElement, IntoElement, ParentElement, Styled, div, px, rgb};

const ACCENT: u32 = 0x73B6FF;

pub fn hero(cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    div()
        .id("inicio-portada")
        .w_full()
        .py_4()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child("DISEÑA · SIMULA · OPERA"),
        )
        .child(Heading::h1("Tu planta, en movimiento.").text_color(colors.fg))
        .child(
            div()
                .max_w(px(560.0))
                .text_sm()
                .text_color(colors.fg_muted)
                .child("Diseña procesos, explora tus proyectos y convierte una idea en una planta lista para simular."),
        )
}
