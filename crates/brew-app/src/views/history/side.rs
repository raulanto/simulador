//! Resumen del historial en el panel izquierdo; el icono abre la pestaña.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::store_form::Sheet;
use crate::views::act_cx;

pub fn history_side(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let muted = cx.theme().colors.fg_muted;
    let ui = &w.history_ui;
    let state = match (w.db.is_some(), w.history.recording()) {
        (false, _) => "Sin base: lo grabado espera en memoria.".to_string(),
        (true, Some(id)) => format!("Grabando la corrida {id}."),
        (true, None) => "Se graba al correr la simulación.".to_string(),
    };
    let recent = ui.runs.iter().take(8).map(|r| {
        div()
            .text_sm()
            .child(format!("{} · {}", r.info.scenario, r.info.id))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().text_xs().text_color(muted).child(state))
        .children(recent)
        .child(
            Button::new("hist-lado-abrir", "Abrir historial")
                .icon(IconName::ExternalLink)
                .variant(ButtonVariant::Secondary)
                .on_click(act_cx(&this, |w, _| {
                    w.history_reload();
                    w.open_page(Sheet::History);
                })),
        )
}
