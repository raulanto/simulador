//! Cuerpo de un equipo con su aspecto: relleno, borde, punteado, forma y opacidad. El color de
//! estado no se pinta aquí: va en la etiqueta, para que se distinga con cualquier relleno.

use brew_core::{Equipment, Line, Shape};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{App, Div, ParentElement, Styled, div, px};

use crate::theme::user_color;

/// El cuerpo de `e`, de `bw` × `bh` px, a `zoom` px por mm. `chosen` lo resalta.
pub fn body(e: &Equipment, chosen: bool, (bw, bh): (f32, f32), zoom: f32, cx: &App) -> Div {
    let colors = &cx.theme().colors;
    let s = &e.style;
    let border = if chosen {
        colors.accent
    } else {
        s.stroke.map_or(colors.border, user_color)
    };
    let width = (s.stroke_mm as f32 * zoom).max(if chosen { 2.0 } else { 1.0 });
    let fig = div()
        .bg(s.fill.map_or(colors.surface, user_color))
        .border(px(width))
        .border_color(border)
        .opacity(s.opacity as f32);
    let fig = if s.line == Line::Dashed {
        fig.border_dashed()
    } else {
        fig
    };
    let short = bw.min(bh);
    // gpui redondea con radios iguales en x e y: cilindro y cono son aproximaciones.
    match s.shape {
        Shape::Auto => fig.rounded_sm(),
        Shape::Rect => fig,
        Shape::Rounded => fig.rounded(px((s.radius_mm as f32 * zoom).min(short / 2.0))),
        Shape::Ellipse => fig.rounded_full(),
        Shape::Cylinder => fig.rounded(px(short * 0.25)),
        Shape::Cone => fig.rounded_bl(px(bw / 2.0)).rounded_br(px(bw / 2.0)),
    }
}

/// El equipo como símbolo ISO 10628 (`symbols.rs`) en lugar de caja: sin fondo ni borde, salvo
/// el resalte si está elegido.
pub fn symbol(
    e: &Equipment,
    project: &brew_core::Project,
    chosen: bool,
    (bw, bh): (f32, f32),
    zoom: f32,
    cx: &App,
) -> Div {
    let colors = &cx.theme().colors;
    let s = &e.style;
    let marks = super::symbols::symbol(e, project, bw, bh);
    let ink = s.stroke.map_or(colors.fg, user_color);
    let bg = s.fill.map_or(colors.surface, user_color);
    let width = (s.stroke_mm as f32 * zoom).max(1.5);
    // Texto del símbolo del banco («M», «VSD», «SSR»), centrado.
    let label = s
        .symbol
        .as_deref()
        .and_then(brew_core::drawing::library::symbol)
        .map(|x| x.label)
        .filter(|l| !l.is_empty());
    let fig = div()
        .opacity(s.opacity as f32)
        .child(
            gpui::canvas(
                |_, _, _| {},
                move |at, _, window, _| super::symbols::paint(&marks, at, bg, ink, width, window),
            )
            .absolute()
            .size_full(),
        )
        .children(label.map(|l| {
            div()
                .absolute()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_size(gpui::px((bh * 0.22).clamp(6.0, 18.0)))
                .text_color(ink)
                .child(l)
        }));
    if chosen {
        fig.border_1().border_dashed().border_color(colors.accent)
    } else {
        fig
    }
}
