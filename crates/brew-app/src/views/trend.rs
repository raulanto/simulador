//! Gráfica en vivo de un sensor con el `RealtimeChart` de Ely.

use brew_core::{Plant, Sensor};
use ely_gpui_component::{charts::RealtimeChart, theme::ActiveTheme};
use gpui::{App, IntoElement, ParentElement, Styled, div, px};

use super::readout;
use crate::app::PlantWindow;

pub fn trend(w: &PlantWindow, plant: &Plant, s: &Sensor, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let values: Vec<f64> = w
        .sim
        .trends
        .get(&s.id)
        .map(|t| t.iter().copied().collect())
        .unwrap_or_default();
    let body = if values.len() < 2 {
        div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Inicia la simulación para ver la tendencia.")
            .into_any_element()
    } else {
        RealtimeChart::new(format!("tendencia-{}", s.id), values, w.sim.pushed)
            .w_full()
            .h(px(120.0))
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_sm().child(format!(
            "{} en vivo: {} · rango {} a {} {} · gráfica en {}",
            s.tag,
            readout::reading(plant, s),
            readout::number(plant, s, s.range.min),
            readout::number(plant, s, s.range.max),
            plant.unit_of(s).symbol(),
            s.unit.symbol()
        )))
        .child(body)
}
