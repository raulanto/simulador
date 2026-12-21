//! Bienvenida al centro, sobre las medusas, con la acción principal «Nuevo proyecto». Deja
//! espacio para que el fondo sea lo primero que se ve; el resto del inicio sigue abajo.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{App, Entity, InteractiveElement, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::act;

pub fn hero(this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    div()
        .id("inicio-portada")
        .w_full()
        .min_h(px(420.0))
        .py_16()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .text_center()
        .gap_3()
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(colors.accent)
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
        .child(
            div().pt_2().child(
                Button::new("inicio-nuevo", "Nuevo proyecto")
                    .icon(IconName::FolderPlus)
                    .variant(ButtonVariant::Primary)
                    .on_click(act(this, |w| w.start_wizard(None))),
            ),
        )
}
