//! Solicitudes de autorización: equipo crítico que un operador pidió encender. Aprobar o
//! rechazar pide el permiso «Autorizar equipo crítico»; lo decide el dominio.

use brew_core::auth::{AuthCommand, Permission};
use brew_core::{Command, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::act;
use super::store_text::request_lines;
use crate::app::PlantWindow;

pub fn requests(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let can = plant.can(&w.user, Permission::AuthorizeCritical);
    let lines = request_lines(plant);
    let rows = plant.requests().iter().zip(lines).map(|(r, line)| {
        let resolve = |key: &str, label: &'static str, approve: bool| {
            let request_id = r.id.clone();
            Button::new(format!("{key}-{}", r.id), label)
                .variant(if approve {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .disabled(!can)
                .on_click(act(&this, move |w| {
                    w.run(Command::Auth(AuthCommand::Resolve {
                        request_id: request_id.clone(),
                        approve,
                    }))
                }))
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .child(div().text_sm().child(line))
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(resolve("aprobar", "Aprobar", true))
                    .child(resolve("rechazar", "Rechazar", false)),
            )
    });
    let empty = plant.requests().is_empty();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(empty.then(|| {
            div()
                .text_sm()
                .text_color(colors.fg_muted)
                .child("Sin solicitudes pendientes.")
        }))
        .children((!can && !empty).then(|| {
            div().text_xs().text_color(colors.fg_muted).child(format!(
                "{} no puede autorizar; cambia de usuario en la barra.",
                w.user_line()
            ))
        }))
        .children(rows)
}
