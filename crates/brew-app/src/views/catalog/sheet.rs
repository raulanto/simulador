//! Piezas comunes de las fichas técnicas: un título de sección y un campo con etiqueta y la
//! norma o el dato de ayuda debajo.

use ely_gpui_component::forms::{FormField, Input};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{App, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;

pub fn section(title: &'static str, cx: &App) -> impl IntoElement {
    div()
        .pt_2()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(cx.theme().colors.fg_muted)
        .child(title.to_uppercase())
}

/// El campo de texto `key` del formulario, con su etiqueta y la ayuda.
pub fn text(
    w: &PlantWindow,
    key: &'static str,
    label: &'static str,
    help: &str,
) -> impl IntoElement {
    FormField::new(format!("ficha-{key}"), label)
        .description(help.to_string())
        .children(w.form.field(key).map(Input::new))
}

/// Un dato de solo lectura: etiqueta y valor en una línea.
pub fn fact(label: &'static str, value: String, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .text_xs()
        .child(
            div()
                .w_24()
                .flex_none()
                .text_color(cx.theme().colors.fg_muted)
                .child(label),
        )
        .child(div().flex_1().child(value))
}
