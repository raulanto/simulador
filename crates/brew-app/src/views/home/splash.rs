//! Pantalla de entrada, antes del inicio: las medusas a la izquierda (dos tercios) y, tras una
//! línea, una columna lisa con «Comenzar» y el botón «Entrar» (o Intro), que pasa al inicio.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    shell::{WindowControls, drag_region},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::app::PlantWindow;
use crate::views::act;

pub fn splash(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    div()
        .size_full()
        .flex()
        .min_h_0()
        .child(
            div()
                .relative()
                .h_full()
                .w(relative(2.0 / 3.0))
                .overflow_hidden()
                .when(w.prefs.jellyfish, |d| {
                    d.child(super::jellyfish::background(cx))
                }),
        )
        .child(
            div()
                .h_full()
                .flex_1()
                .flex()
                .flex_col()
                .border_l_1()
                .border_color(colors.border)
                .bg(colors.bg)
                .child(Bar)
                .children(super::boot_notice(w, &this, cx))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .px_10()
                        .pb_16()
                        .flex()
                        .flex_col()
                        .justify_end()
                        .gap_4()
                        .child(Heading::h2("Comenzar").text_color(colors.fg))
                        .child(
                            Button::new("entrada-entrar", "Entrar")
                                .variant(ButtonVariant::Primary)
                                .full_width()
                                .on_click(act(&this, |w| w.enter_home())),
                        )
                        .child(
                            div()
                                .pt_8()
                                .text_xs()
                                .text_color(colors.fg_muted)
                                .child(format!(
                                    "Simulador de planta · versión {}",
                                    env!("CARGO_PKG_VERSION")
                                )),
                        ),
                ),
        )
}

/// Barra de título de la columna: arrastra la ventana y trae sus botones.
#[derive(IntoElement)]
struct Bar;

impl RenderOnce for Bar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        drag_region("entrada-barra", window, cx)
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .h(px(36.0))
            .child(div().flex_1())
            .child(
                div()
                    .occlude()
                    .child(WindowControls::new("entrada-ventana")),
            )
    }
}
