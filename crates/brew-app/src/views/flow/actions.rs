//! Lo que hace y espera el nodo: acciones sobre equipos (con su etiqueta y color de estado) y
//! condiciones de avance, con botones para agregar ≥, ≤, «entre», «=», tiempo y «sin fallas».

use brew_core::{Condition, ElementId, Plant, Step, StepAction, StepKind};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    data_display::Badge,
    forms::{Choice, Select},
    primitives::IconName,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder};

use super::node::{pick, row, section};
use super::{condition, on};
use crate::app::sequence_window::SequenceWindow;
use crate::theme::state_tone;

pub fn actions(
    plant: &Plant,
    step: &Step,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let id = &step.id;
    let equipment: Vec<Choice> = plant
        .project
        .equipment
        .iter()
        .map(|e| Choice::new(e.id.0.clone(), format!("{} · {}", e.tag, e.kind.label())))
        .collect();
    let rows = step.actions.iter().enumerate().map(|(k, a)| {
        let state = plant
            .project
            .equipment(&a.equipment_id)
            .map(|e| (e.tag.clone(), e.state));
        let dot = state.map(|(tag, st)| Badge::new(tag).tone(state_tone(st)).dot());
        row()
            .children(dot)
            .child(
                div().flex_1().min_w_0().child(
                    crate::views::form::select(
                        ("equipo", k),
                        equipment.clone(),
                        None,
                        "Sin equipos en el plano",
                    )
                    .selected(a.equipment_id.0.clone())
                    .on_change(pick(this, id, move |s, v| {
                        if let Some(a) = s.actions.get_mut(k) {
                            a.equipment_id = ElementId::new(v);
                        }
                    })),
                ),
            )
            .child(
                Select::new(
                    ("accion", k),
                    [Choice::new("on", "Encender"), Choice::new("off", "Apagar")],
                )
                .selected(if a.turn_on { "on" } else { "off" })
                .on_change(pick(this, id, move |s, v| {
                    if let Some(a) = s.actions.get_mut(k) {
                        a.turn_on = v == "on";
                    }
                })),
            )
            .child(
                IconButton::new(("quitar-accion", k), IconName::X)
                    .tooltip("Quitar la acción")
                    .on_click({
                        let id = id.clone();
                        on(this, move |w, cx| {
                            w.change_step(id.clone(), cx, move |s| {
                                if k < s.actions.len() {
                                    s.actions.remove(k);
                                }
                            })
                        })
                    }),
            )
    });
    let first = plant.project.equipment.first().map(|e| e.id.clone());
    let add = {
        let id = id.clone();
        Button::new("mas-accion", "+ Acción")
            .variant(ButtonVariant::Ghost)
            .disabled(first.is_none())
            .on_click(on(this, move |w, cx| {
                let Some(equipment_id) = first.clone() else {
                    return;
                };
                w.change_step(id.clone(), cx, move |s| {
                    s.actions.push(StepAction {
                        equipment_id,
                        turn_on: true,
                    })
                })
            }))
    };
    section("Acciones", cx).children(rows).child(add)
}

pub fn conditions(
    plant: &Plant,
    step: &Step,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let title = match step.kind {
        StepKind::Decision => "Pregunta (Sí si se cumple todo)",
        StepKind::Authorization => "Además espera",
        _ => "Avanza si",
    };
    let rows = step
        .advance
        .iter()
        .enumerate()
        .map(|(k, c)| condition::condition_row(plant, &step.id, k, c, this, cx));
    let sensor = plant.project.sensors.first().map(|s| {
        (
            s.id.clone(),
            s.range.min,
            s.range.max,
            s.resolution.max(0.001),
        )
    });
    let add = |key: &'static str,
               text: &'static str,
               make: fn(&ElementId, f64, f64, f64) -> Vec<Condition>| {
        let (id, sensor) = (step.id.clone(), sensor.clone());
        Button::new(key, text)
            .variant(ButtonVariant::Ghost)
            .on_click(on(this, move |w, cx| {
                let made = match &sensor {
                    Some((s, lo, hi, res)) => make(s, *lo, *hi, *res),
                    None => make(&ElementId::default(), 0.0, 0.0, 0.0),
                };
                w.change_step(id.clone(), cx, move |s| s.advance.extend(made))
            }))
    };
    section(title, cx).children(rows).child(
        div()
            .flex()
            .flex_wrap()
            .gap_1()
            .when(sensor.is_some(), |d| {
                d.child(add("mas-ge", "+ ≥", |s, lo, hi, _| {
                    vec![Condition::SensorAtLeast {
                        sensor_id: s.clone(),
                        value: lo + (hi - lo) / 2.0,
                    }]
                }))
                .child(add("mas-le", "+ ≤", |s, lo, hi, _| {
                    vec![Condition::SensorAtMost {
                        sensor_id: s.clone(),
                        value: lo + (hi - lo) / 2.0,
                    }]
                }))
                .child(add("mas-entre", "+ Entre", |s, lo, hi, _| {
                    let (a, b) = (lo + (hi - lo) / 3.0, lo + (hi - lo) * 2.0 / 3.0);
                    vec![
                        Condition::SensorAtLeast {
                            sensor_id: s.clone(),
                            value: a,
                        },
                        Condition::SensorAtMost {
                            sensor_id: s.clone(),
                            value: b,
                        },
                    ]
                }))
                .child(add("mas-igual", "+ =", |s, lo, hi, res| {
                    let v = lo + (hi - lo) / 2.0;
                    vec![
                        Condition::SensorAtLeast {
                            sensor_id: s.clone(),
                            value: v - res,
                        },
                        Condition::SensorAtMost {
                            sensor_id: s.clone(),
                            value: v + res,
                        },
                    ]
                }))
            })
            .child(add("mas-tiempo", "+ Tiempo", |_, _, _, _| {
                vec![Condition::ElapsedAtLeast { seconds: 60.0 }]
            }))
            .child(add("mas-fallas", "+ Sin fallas", |_, _, _, _| {
                vec![Condition::NoEquipmentFault]
            }))
            .child(add("mas-formula", "+ Fórmula", |_, _, _, _| {
                vec![Condition::Formula {
                    expr: "PARAM(\"tiempo_etapa\")>=60".into(),
                }]
            })),
    )
}
