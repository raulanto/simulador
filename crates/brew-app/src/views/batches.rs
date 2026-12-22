//! Tarjetas de KPIs del lote y el tono de su estado; las usa la pestaña «Lotes».

use brew_core::{BatchStatus, Plant};
use ely_gpui_component::{
    data_display::{KpiCard, Statistic, Tone},
    primitives::IconName,
};
use gpui::{IntoElement, ParentElement, Styled, div};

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
