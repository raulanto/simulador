//! Accesos rápidos a los proyectos recientes.

use brew_db::ProjectRow;
use ely_gpui_component::{
    data_display::{Badge, Tone},
    layout::{Card, CardHeader, SimpleGrid},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

use crate::app::PlantWindow;
use crate::views::act_cx;

pub fn recent(rows: &[ProjectRow], this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let cards: Vec<_> = rows
        .iter()
        .filter(|row| !row.archived)
        .take(6)
        .map(|row| {
            let id = row.id.clone();
            let description = format!(
                "{} · {}",
                if row.kind.is_empty() {
                    "Sin tipo"
                } else {
                    &row.kind
                },
                row.updated.get(..10).unwrap_or(&row.updated)
            );
            div()
                .id(gpui::SharedString::from(format!("reciente-{}", row.id)))
                .cursor_pointer()
                .hover(|d| d.opacity(0.88))
                .on_click(act_cx(this, move |w, cx| w.enter_project(&id, cx)))
                .child(
                    Card::new()
                        .header(CardHeader::new(row.name.clone()).description(description))
                        .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                            "{} equipos · {} sensores",
                            row.summary.equipment, row.summary.sensors
                        ))),
                )
        })
        .collect();
    let body = if cards.is_empty() {
        div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Todavía no hay proyectos.")
            .into_any_element()
    } else {
        SimpleGrid::new("inicio-recientes", px(220.0), px(12.0))
            .children(cards)
            .into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(Heading::h3("Recientes"))
                .child(Badge::new("Acceso rápido").tone(Tone::Neutral)),
        )
        .child(body)
}
