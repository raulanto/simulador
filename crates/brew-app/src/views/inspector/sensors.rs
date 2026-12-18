//! Pestaña «Sensores»: cada sensor con su lectura en vivo, su rango y su icono para
//! graficarlo; debajo, la gráfica del elegido.

use brew_core::{Equipment, Plant, Sensor};
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::trend::trend;
use crate::views::{act, readout};

fn sensor_line(s: &Sensor) -> String {
    let unit = s.unit.symbol();
    format!(
        "Rango {} a {} {unit} · resolución {}",
        s.range.min, s.range.max, s.resolution,
    )
}

/// Cada sensor con su lectura en vivo y su botón para graficarlo; debajo, la tendencia.
pub fn sensors(
    w: &PlantWindow,
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    let own: Vec<&Sensor> = plant
        .project
        .sensors
        .iter()
        .filter(|s| s.equipment_id == e.id)
        .collect();
    let charted = own
        .iter()
        .find(|s| w.chart.as_ref() == Some(&s.id))
        .or(own.first())
        .copied();
    let mut rows: Vec<gpui::AnyElement> = own
        .iter()
        .map(|s| {
            let id = s.id.clone();
            let on = charted.is_some_and(|c| c.id == s.id);
            // Etiqueta, lectura y gráfica en una línea; los datos del sensor debajo.
            div()
                .flex()
                .flex_col()
                .text_sm()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(s.tag.clone()),
                        )
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(readout::reading(plant, s)),
                        )
                        .child(
                            IconButton::new(format!("graficar-{}", s.id), IconName::ChartLine)
                                .tooltip(format!("Graficar {} en vivo", s.tag))
                                .variant(if on {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Ghost
                                })
                                .on_click(act(this, move |w| w.show_trend(id.clone()))),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().colors.fg_muted)
                        .child(sensor_line(s)),
                )
                .into_any_element()
        })
        .collect();
    rows.extend(charted.map(|s| trend(w, plant, s, cx).into_any_element()));
    rows
}
