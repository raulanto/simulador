//! Resumen de «Estadísticas» en el panel izquierdo; el icono abre la pestaña.

use brew_core::Plant;
use brew_core::stats::{Category, report};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::store_form::Sheet;
use crate::views::act_cx;

pub fn statistics_side(plant: &Plant, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let muted = cx.theme().colors.fg_muted;
    let r = report(plant, None);
    let lines = r
        .of(Category::Entities)
        .chain(
            r.of(Category::Resources)
                .filter(|x| x.key.ends_with("/uso")),
        )
        .filter(|x| x.value != 0.0)
        .take(12)
        .map(|x| {
            div()
                .flex()
                .justify_between()
                .text_sm()
                .child(format!("{} · {}", x.subject, x.metric))
                .child(format!("{:.2} {}", x.value, x.unit))
        });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(format!("Medido: {:.0} s", r.time_s)),
        )
        .children(lines)
        .child(
            Button::new("est-lado-abrir", "Abrir estadísticas")
                .icon(IconName::ExternalLink)
                .variant(ButtonVariant::Secondary)
                .on_click(act_cx(&this, |w, _| w.open_page(Sheet::Statistics))),
        )
}
