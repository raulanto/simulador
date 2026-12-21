//! Lotes en el panel lateral: la etapa, el lote abierto y un botón a la pestaña «Lotes»
//! (`pages/lots.rs`), donde se crean, cierran y cancelan y se ve la trazabilidad. Aquí también
//! las tarjetas de KPIs.

use brew_core::{BatchStatus, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{KpiCard, Statistic, Tone},
    primitives::IconName,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use super::act;
use super::store_text::batch_lines;
use crate::app::PlantWindow;
use crate::app::dock::ViewKind;
use crate::app::store_form::Sheet;

pub(crate) fn tone(s: BatchStatus) -> Tone {
    match s {
        BatchStatus::Open => Tone::Info,
        BatchStatus::Closed => Tone::Success,
        BatchStatus::Cancelled => Tone::Neutral,
    }
}

pub fn kpi_cards(plant: &Plant, batch: &brew_core::ElementId) -> impl IntoElement {
    let k = plant.kpis(batch).unwrap_or_default();
    let card = |id: &str, label: &str, v: Option<f64>, suffix: &str, icon| {
        KpiCard::new(
            Statistic::new(format!("{id}-{batch}"), label.to_string(), v.unwrap_or(0.0))
                .decimals(1)
                .suffix(suffix.to_string()),
        )
        .icon(icon)
        .caption(if v.is_some() { "" } else { "sin dato todavía" })
    };
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(card(
            "rendimiento",
            "Rendimiento",
            k.yield_pct,
            " %",
            IconName::ChartColumn,
        ))
        .child(card(
            "eficiencia",
            "Eficiencia de macerado",
            k.mash_efficiency_pct,
            " %",
            IconName::Activity,
        ))
        .child(card(
            "energia",
            "Energía",
            Some(k.energy_kwh),
            " kWh",
            IconName::Zap,
        ))
        .child(card(
            "alertas",
            "Alertas",
            Some(k.alerts as f64),
            "",
            IconName::Bell,
        ))
}

pub fn batches(
    _w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    _cx: &App,
) -> impl IntoElement {
    let p = &plant.project;
    let open = p.open_batch().map(|b| b.id.clone());
    div()
        .id("lotes")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .overflow_y_scroll()
        .child(
            Button::new("abrir-pagina-lotes", "Abrir Lotes")
                .icon(IconName::ClipboardCheck)
                .variant(ButtonVariant::Primary)
                .on_click(act(&this, |w| w.open_page(Sheet::LotsPage))),
        )
        .child(
            div()
                .text_sm()
                .child(format!("Etapa {}", p.stage_text(plant.stage))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .text_sm()
                .children(batch_lines(plant)),
        )
        .children(open.as_ref().map(|id| kpi_cards(plant, id)))
        .child(div().text_xs().child(format!(
            "{} lotes de producción en el historial",
            p.batches.len()
        )))
        .child(
            Button::new("ver-kpis", "KPIs en el panel")
                .variant(ButtonVariant::Ghost)
                .on_click(act(&this, |w| {
                    w.dock.open(ViewKind::Kpis);
                    w.show_bottom = true;
                })),
        )
}
