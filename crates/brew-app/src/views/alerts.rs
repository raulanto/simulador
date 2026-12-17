//! Alertas abiertas primero, después las resueltas recientes; las activas se reconocen aquí.
//! No usa `AlertList` de Ely porque esa revisión escribe sus estados y botones en inglés.

use brew_core::{AlertState, Command, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use super::act;
use crate::app::PlantWindow;
use crate::app::session::clock;
use crate::theme::severity_tone;

const RESOLVED_SHOWN: usize = 20;

pub fn alerts(plant: &Plant, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let all = plant.alerts().all();
    let open = all.iter().rev().filter(|a| a.state.is_open());
    let resolved = all
        .iter()
        .rev()
        .filter(|a| !a.state.is_open())
        .take(RESOLVED_SHOWN);
    let count = plant.alerts().open().count();
    let rows = open.chain(resolved).map(|a| {
        let sensor = plant.project.sensor(&a.sensor_id);
        let tag = sensor.map_or(a.sensor_id.0.clone(), |s| s.tag.clone());
        let unit = sensor.map_or("", |s| s.unit.symbol());
        let state_tone = match a.state {
            AlertState::Active => severity_tone(a.severity),
            AlertState::Acknowledged => Tone::Neutral,
            AlertState::Resolved => Tone::Success,
        };
        let id = a.id.clone();
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(
                Badge::new(a.severity.label())
                    .tone(severity_tone(a.severity))
                    .dot(),
            )
            .child(div().flex_1().min_w_0().child(format!(
                "{tag}: {:.1} {unit} cruzó {} {unit} · t = {}",
                a.value,
                a.threshold,
                clock(a.raised_at_s)
            )))
            .child(Badge::new(a.state.label()).tone(state_tone))
            .children((a.state == AlertState::Active).then(|| {
                Button::new(format!("reconocer-{}", a.id), "Reconocer")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(&this, move |w| {
                        w.run(Command::AcknowledgeAlert {
                            alert_id: id.clone(),
                        })
                    }))
            }))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .min_h_0()
        .flex_1()
        .child(Heading::h4(format!("Alertas ({count} abiertas)")))
        .child(
            div()
                .id("alertas")
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(rows)
                .children(all.is_empty().then(|| {
                    div()
                        .text_sm()
                        .text_color(colors.fg_muted)
                        .child("Sin alertas.")
                })),
        )
}
