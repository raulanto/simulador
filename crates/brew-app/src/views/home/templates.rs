//! Plantillas en tarjetas chicas: lo que traen y el botón para empezar un proyecto con ella.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::{Card, CardHeader, SimpleGrid},
    primitives::IconName,
    theme::{ActiveTheme, ControlSize},
    typography::Heading,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::app::workspace::Db;
use crate::views::act;

pub fn templates(db: &Db, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let rows = db.ws.borrow().templates().unwrap_or_default();
    let cards = rows.into_iter().map(|t| {
        let s = &t.summary;
        let id = t.id.clone();
        Card::new()
            .header(CardHeader::new(t.name.clone()).description(if t.builtin {
                format!("{} · de fábrica", t.kind)
            } else {
                format!("{} · propia", t.kind)
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .line_clamp(2)
                            .text_ellipsis()
                            .child(t.description.clone()),
                    )
                    .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                        "{} equipos · {} sensores · {} tipos · {} materiales · {} secuencias",
                        s.equipment, s.sensors, s.catalog, s.materials, s.sequences
                    )))
                    .child(
                        div().pt_1().flex().justify_end().child(
                            Button::new(format!("usar-{}", t.id), "Usar plantilla")
                                .icon(IconName::FolderPlus)
                                .variant(ButtonVariant::Outline)
                                .size(ControlSize::Sm)
                                .on_click(act(&this, move |w| w.start_wizard(Some(&id)))),
                        ),
                    ),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_baseline()
                .gap_3()
                .child(Heading::h3("Plantillas"))
                .child(
                    div().text_sm().text_color(colors.fg_muted).child(
                        "Incluyen roles y usuarios; en el asistente eliges qué partes copiar.",
                    ),
                ),
        )
        .child(SimpleGrid::new("inicio-plantillas", px(280.0), px(16.0)).children(cards))
}
