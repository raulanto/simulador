//! Parámetros de los equipos y sensores que usa el paso: potencia y umbrales de alarma. Los parámetros se cambian
//! con `SetPower` y `SetSensor`, con los mismos permisos y deshacer que el resto.

use brew_core::{Command, EditCommand, ElementId, Plant, Sensor, Step};
use ely_gpui_component::{forms::NumberInput, theme::ActiveTheme};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::condition::decimals;
use super::node::{row, section};
use crate::app::sequence_window::SequenceWindow;

/// Potencia de los equipos que mueve el paso y umbrales de los sensores que espera.
pub fn params(
    plant: &Plant,
    step: &Step,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let mut equipment: Vec<&ElementId> = step.actions.iter().map(|a| &a.equipment_id).collect();
    equipment.dedup();
    let mut sensors: Vec<&Sensor> = step
        .advance
        .iter()
        .filter_map(|c| c.sensor())
        .filter_map(|id| plant.project.sensor(id))
        .collect();
    sensors.dedup_by(|a, b| a.id == b.id);
    if equipment.is_empty() && sensors.is_empty() {
        return section("Parámetros", cx)
            .child(
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child("El paso no usa equipos ni sensores."),
            )
            .into_any_element();
    }
    let power = equipment
        .into_iter()
        .filter_map(|id| plant.project.equipment(id))
        .map(|e| {
            let (this, id) = (this.clone(), e.id.clone());
            row()
                .child(div().w_24().text_sm().child(format!("{} potencia", e.tag)))
                .child(
                    div().flex_1().child(
                        NumberInput::new(format!("potencia-{}", e.id), e.power_w.unwrap_or(0.0))
                            .range(0.0, 100_000.0)
                            .step(100.0)
                            .suffix("W")
                            .on_commit(move |v, _, cx| {
                                let equipment_id = id.clone();
                                this.update(cx, |w, cx| {
                                    let power_w = (v > 0.0).then_some(v);
                                    w.run(
                                        Command::Edit(EditCommand::SetPower {
                                            equipment_id,
                                            power_w,
                                        }),
                                        cx,
                                    );
                                    cx.notify();
                                })
                            }),
                    ),
                )
        });
    let thresholds = sensors.into_iter().flat_map(|s| {
        s.alarms.iter().enumerate().map(move |(k, t)| {
            let (this, sensor) = (this.clone(), s.clone());
            let cmp = if t.limit.is_high() { ">" } else { "<" };
            // Se muestra y se captura en la unidad de visualización; se guarda en SI.
            let (lo, hi) = (plant.shown(s, s.range.min), plant.shown(s, s.range.max));
            let (unit, ctx) = (plant.unit_of(s), plant.unit_context(s));
            row()
                .child(
                    div()
                        .w_24()
                        .text_sm()
                        .child(format!("{} {} {cmp}", s.tag, t.limit.code())),
                )
                .child(
                    div().flex_1().child(
                        NumberInput::new(format!("umbral-{}-{k}", s.id), plant.shown(s, t.value))
                            .range(lo.min(hi), lo.max(hi))
                            .precision(decimals(s.resolution))
                            .suffix(plant.unit_of(s).symbol())
                            .on_commit(move |v, _, cx| {
                                let mut sensor = sensor.clone();
                                if let Some(t) = sensor.alarms.get_mut(k) {
                                    t.value = unit.to_si(v, ctx);
                                }
                                this.update(cx, |w, cx| {
                                    w.run(
                                        Command::Edit(EditCommand::SetSensor {
                                            sensor: Box::new(sensor),
                                        }),
                                        cx,
                                    );
                                    cx.notify();
                                })
                            }),
                    ),
                )
        })
    });
    section("Parámetros de equipos y sensores", cx)
        .children(power)
        .children(thresholds)
        .into_any_element()
}
