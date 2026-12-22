//! Fila de una condición del nodo: sensor, comparador y valor en su unidad y dentro de su rango
//! (con la lectura actual), tiempo en el paso, equipo y estado, o una fórmula (ADR 0010).

use brew_core::{Condition, ElementId, EquipmentState, Plant};
use ely_gpui_component::{
    buttons::IconButton,
    forms::{Choice, InlineEdit, NumberInput, Select},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::node::row;
use super::on;
use crate::app::sequence_window::SequenceWindow;
use crate::views::readout::reading;

/// Decimales que tiene sentido mostrar con la resolución del sensor.
pub(super) fn decimals(resolution: f64) -> usize {
    if resolution <= 0.0 || !resolution.is_finite() {
        return 1;
    }
    (-resolution.log10()).ceil().clamp(0.0, 3.0) as usize
}

/// Cambia la condición `k` del paso `id`.
fn change(
    this: &Entity<SequenceWindow>,
    id: &ElementId,
    k: usize,
    f: impl Fn(&mut Condition, String) + Clone + 'static,
) -> impl Fn(String, &mut gpui::Window, &mut App) + 'static {
    let (this, id) = (this.clone(), id.clone());
    move |v, _, cx| {
        let (id, f) = (id.clone(), f.clone());
        this.update(cx, |w, cx| {
            w.change_step(id, cx, move |s| {
                if let Some(c) = s.advance.get_mut(k) {
                    f(c, v)
                }
            });
            cx.notify();
        })
    }
}

fn value(c: &mut Condition, v: f64) {
    if let Condition::SensorAtLeast { value, .. } | Condition::SensorAtMost { value, .. } = c {
        *value = v;
    }
}

pub fn condition_row(
    plant: &Plant,
    id: &ElementId,
    k: usize,
    c: &Condition,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let remove = {
        let id = id.clone();
        IconButton::new(("quitar-condicion", k), IconName::X)
            .tooltip("Quitar la condición")
            .on_click(on(this, move |w, cx| {
                w.change_step(id.clone(), cx, move |s| {
                    if k < s.advance.len() {
                        s.advance.remove(k);
                    }
                })
            }))
    };
    let pick = |f: fn(&mut Condition, String)| {
        let inner = change(this, id, k, f);
        move |v: &gpui::SharedString, window: &mut gpui::Window, cx: &mut App| {
            inner(v.to_string(), window, cx)
        }
    };
    let body: AnyElement = match c {
        Condition::SensorAtLeast {
            sensor_id,
            value: v,
        }
        | Condition::SensorAtMost {
            sensor_id,
            value: v,
        } => {
            let sensor = plant.project.sensor(sensor_id);
            let sensors: Vec<Choice> = plant
                .project
                .sensors
                .iter()
                .map(|s| Choice::new(s.id.0.clone(), format!("{} ({})", s.tag, s.unit.symbol())))
                .collect();
            let at_least = matches!(c, Condition::SensorAtLeast { .. });
            let (lo, hi, unit, res) = sensor.map_or((f64::MIN, f64::MAX, "", 0.1), |s| {
                (s.range.min, s.range.max, s.unit.symbol(), s.resolution)
            });
            let commit = change(this, id, k, |c, v| value(c, v.parse().unwrap_or(f64::NAN)));
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .child(
                    row()
                        .child(
                            div().flex_1().min_w_0().child(
                                crate::views::form::select(
                                    ("sensor", k),
                                    sensors,
                                    None,
                                    "Sin sensores",
                                )
                                .selected(sensor_id.0.clone())
                                .on_change(pick(|c, v| {
                                    if let Condition::SensorAtLeast { sensor_id, .. }
                                    | Condition::SensorAtMost { sensor_id, .. } = c
                                    {
                                        *sensor_id = ElementId::new(v);
                                    }
                                })),
                            ),
                        )
                        .child(
                            Select::new(
                                ("comparador", k),
                                [Choice::new("ge", "≥"), Choice::new("le", "≤")],
                            )
                            .selected(if at_least { "ge" } else { "le" })
                            .on_change(pick(|c, v| {
                                let (Condition::SensorAtLeast { sensor_id, value }
                                | Condition::SensorAtMost { sensor_id, value }) = c.clone()
                                else {
                                    return;
                                };
                                *c = if v == "ge" {
                                    Condition::SensorAtLeast { sensor_id, value }
                                } else {
                                    Condition::SensorAtMost { sensor_id, value }
                                };
                            })),
                        ),
                )
                .child(
                    row()
                        .child(
                            div().flex_1().child(
                                NumberInput::new(("valor", k), *v)
                                    .range(lo.min(*v), hi.max(*v))
                                    .step(res.max(0.001) * 10.0)
                                    .precision(decimals(res))
                                    .suffix(unit)
                                    .on_commit(move |v, w, cx| commit(v.to_string(), w, cx)),
                            ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors.fg_muted)
                                .child(sensor.map_or("sensor inexistente".into(), |s| {
                                    format!(
                                        "{} a {} · ahora {}",
                                        s.range.min,
                                        s.range.max,
                                        reading(plant, s)
                                    )
                                })),
                        ),
                )
                .into_any_element()
        }
        Condition::ElapsedAtLeast { seconds } => {
            let commit = change(this, id, k, |c, v| {
                if let Condition::ElapsedAtLeast { seconds } = c {
                    *seconds = v.parse::<f64>().unwrap_or(0.0).max(0.0);
                }
            });
            row()
                .flex_1()
                .child(div().text_sm().child("Tiempo en el paso ≥"))
                .child(
                    div().flex_1().child(
                        NumberInput::new(("segundos", k), *seconds)
                            .range(0.0, 86_400.0)
                            .step(10.0)
                            .suffix("s")
                            .on_commit(move |v, w, cx| commit(v.to_string(), w, cx)),
                    ),
                )
                .into_any_element()
        }
        Condition::EquipmentIs {
            equipment_id,
            state,
        } => {
            let equipment: Vec<Choice> = plant
                .project
                .equipment
                .iter()
                .map(|e| Choice::new(e.id.0.clone(), e.tag.clone()))
                .collect();
            row()
                .flex_1()
                .child(
                    div().flex_1().child(
                        crate::views::form::select(
                            ("cond-equipo", k),
                            equipment,
                            None,
                            "Sin equipos en el plano",
                        )
                        .selected(equipment_id.0.clone())
                        .on_change(pick(|c, v| {
                            if let Condition::EquipmentIs { equipment_id, .. } = c {
                                *equipment_id = ElementId::new(v);
                            }
                        })),
                    ),
                )
                .child(
                    Select::new(
                        ("cond-estado", k),
                        [EquipmentState::On, EquipmentState::Off]
                            .map(|s| Choice::new(format!("{s:?}"), s.label())),
                    )
                    .selected(format!("{state:?}"))
                    .on_change(pick(|c, v| {
                        if let Condition::EquipmentIs { state, .. } = c {
                            *state = if v == "On" {
                                EquipmentState::On
                            } else {
                                EquipmentState::Off
                            };
                        }
                    })),
                )
                .into_any_element()
        }
        Condition::Formula { expr } => {
            let commit = change(this, id, k, |c, v| {
                if let Condition::Formula { expr } = c {
                    *expr = v;
                }
            });
            // El motivo del error sale bajo el campo; se guarda igual, como las demás.
            let error = brew_core::formula::parse(expr).err().map(|e| e.to_string());
            row()
                .flex_1()
                .items_start()
                .child(div().text_sm().child("Fórmula"))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .child(
                            InlineEdit::new(("formula", k), expr.clone())
                                .placeholder("TAG(\"TT-101\")>=65")
                                .on_commit(move |v, w, cx| commit(v.to_string(), w, cx)),
                        )
                        .children(
                            error.map(|e| div().text_xs().text_color(colors.danger).child(e)),
                        ),
                )
                .into_any_element()
        }
        other => div()
            .flex_1()
            .text_sm()
            .child(other.describe(&plant.project))
            .into_any_element(),
    };
    row()
        .items_start()
        .child(body)
        .child(remove)
        .into_any_element()
}
