//! Variables a medir como chips con su icono y su tipo en el tooltip; los sensores eligen la
//! medida (promedio, mínimo, máximo o al final) y se agregan desde menús por grupo.

use brew_core::experiment::{Experiment, ResponseKind};
use brew_core::{ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::{Icon, IconName, Tooltip},
    theme::{ActiveTheme, IconSize},
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;
use crate::views::act;
use crate::views::rules::menu;

const SENSOR_STATS: [(&str, u8); 4] = [
    ("promedio", 0),
    ("mínimo", 1),
    ("máximo", 2),
    ("al final", 3),
];

fn sensor_kind(stat: u8, sensor_id: ElementId) -> ResponseKind {
    match stat {
        1 => ResponseKind::SensorMin { sensor_id },
        2 => ResponseKind::SensorMax { sensor_id },
        3 => ResponseKind::SensorFinal { sensor_id },
        _ => ResponseKind::SensorMean { sensor_id },
    }
}

/// Grupo de la variable, para su icono y su tooltip.
fn group(k: &ResponseKind) -> (IconName, &'static str) {
    match k {
        ResponseKind::SensorMean { .. }
        | ResponseKind::SensorMin { .. }
        | ResponseKind::SensorMax { .. }
        | ResponseKind::SensorFinal { .. } => (IconName::Gauge, "Sensor"),
        ResponseKind::NodeEntered { .. } | ResponseKind::NodeBusy { .. } => {
            (IconName::Workflow, "Paso de la secuencia")
        }
        ResponseKind::Stock { .. } => (IconName::Box, "Existencias"),
        ResponseKind::Statistic { .. } => (IconName::ChartBar, "Estadística"),
        ResponseKind::Formula { .. } => (IconName::SquareFunction, "Fórmula"),
        _ => (IconName::Activity, "Indicador del proceso"),
    }
}

pub(super) fn responses(
    plant: &Plant,
    d: &Experiment,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let p = &plant.project;
    let chips = d.responses.iter().enumerate().map(|(i, r)| {
        let (icon, kind) = group(r);
        let stat = r.sensor().map(|id| {
            let id = id.clone();
            menu(
                ("exp-estad", i),
                "Medida",
                SENSOR_STATS.map(|(t, s)| (s, t.to_string())),
                can,
                this,
                move |w, s, _| {
                    let id = id.clone();
                    w.change_experiment(|e| e.responses[i] = sensor_kind(s, id))
                },
            )
        });
        div()
            .id(("exp-var", i))
            .flex()
            .items_center()
            .gap_1()
            .pl_2()
            .rounded_full()
            .border_1()
            .border_color(cx.theme().colors.border)
            .tooltip(Tooltip::text(kind))
            .child(
                Icon::new(icon)
                    .size(IconSize::Sm)
                    .color(cx.theme().colors.fg_muted),
            )
            .child(div().text_sm().child(r.label(p)))
            .children(stat)
            .child(
                Button::new(("exp-quitar-var", i), "")
                    .icon(IconName::X)
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, move |w| {
                        w.change_experiment(|e| {
                            e.responses.remove(i);
                        })
                    })),
            )
    });
    let steps = d
        .start_sequence
        .as_ref()
        .and_then(|s| p.sequence(s))
        .map(|s| {
            s.steps
                .iter()
                .enumerate()
                .flat_map(|(i, st)| {
                    [
                        (
                            ResponseKind::NodeEntered { step: i },
                            format!("Entradas · {} {}", i + 1, st.label),
                        ),
                        (
                            ResponseKind::NodeBusy { step: i },
                            format!("Ocupado · {} {}", i + 1, st.label),
                        ),
                    ]
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let add = |w: &mut PlantWindow, k: ResponseKind, _: &mut gpui::Context<PlantWindow>| {
        w.change_experiment(|e| {
            if !e.responses.contains(&k) {
                e.responses.push(k)
            }
        })
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().flex().flex_wrap().gap_2().children(chips))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(menu(
                    "exp-agregar",
                    "+ Indicador",
                    ResponseKind::PLAIN.map(|k| {
                        let t = k.label(p);
                        (k, t)
                    }),
                    can,
                    this,
                    add,
                ))
                .child(menu(
                    "exp-agregar-sensor",
                    "+ Sensor",
                    p.sensors.iter().map(|s| {
                        (
                            ResponseKind::SensorMean {
                                sensor_id: s.id.clone(),
                            },
                            s.tag.clone(),
                        )
                    }),
                    can,
                    this,
                    add,
                ))
                .child(menu("exp-agregar-paso", "+ Paso", steps, can, this, add))
                .child(menu(
                    "exp-agregar-material",
                    "+ Existencias",
                    p.inventory.materials.iter().map(|m| {
                        (
                            ResponseKind::Stock {
                                material_id: m.id.clone(),
                            },
                            m.name.clone(),
                        )
                    }),
                    can,
                    this,
                    add,
                ))
                .child(menu(
                    "exp-agregar-estadistica",
                    "+ Estadística",
                    // Lo más usado de Arena; el resto sale en la pestaña Estadísticas.
                    brew_core::stats::report(plant, d.start_sequence.as_ref())
                        .rows
                        .into_iter()
                        .filter(|r| !r.key.ends_with("max") && !r.key.ends_with("/min"))
                        .map(|r| {
                            let label = format!("{} · {}", r.category.label(), r.label());
                            (
                                ResponseKind::Statistic {
                                    key: r.key,
                                    label: label.clone(),
                                },
                                label,
                            )
                        }),
                    can,
                    this,
                    add,
                ))
                .child(menu(
                    "exp-agregar-costo",
                    "+ Costo",
                    // Costeo de la réplica (ADR 0011), con su IC como cualquier variable.
                    [
                        ("COSTO()".to_string(), "Costo total".to_string()),
                        ("COSTO_LITRO()".to_string(), "Costo por litro".to_string()),
                    ]
                    .into_iter()
                    .chain(brew_core::cost::Concept::ALL.into_iter().map(|c| {
                        (
                            format!("COSTO(\"{}\")", c.key()),
                            format!("Costo: {}", c.label()),
                        )
                    }))
                    .map(|(expr, label)| {
                        (
                            ResponseKind::Formula {
                                expr,
                                label: label.clone(),
                            },
                            label,
                        )
                    }),
                    can,
                    this,
                    add,
                ))
                .child(menu(
                    "exp-agregar-formula",
                    "+ Fórmula",
                    // Las variables con nombre de la pestaña Fórmulas, medidas al final de la réplica.
                    p.formulas.variables.iter().map(|f| {
                        (
                            ResponseKind::Formula {
                                expr: f.name.clone(),
                                label: f.name.clone(),
                            },
                            f.name.clone(),
                        )
                    }),
                    can,
                    this,
                    add,
                )),
        )
}
