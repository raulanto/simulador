//! Pestaña «Experimentos» (ADR 0007): elegir o crear uno, su definición (réplicas, semilla,
//! duración, calentamiento, secuencia al inicio y escenario), las variables a medir, la corrida
//! con su avance y los resultados (`results.rs`).

mod results;
mod side;

pub use side::experiments_side;

use brew_core::experiment::{Experiment, Override, ResponseKind, SeedMode, problems};
use brew_core::{Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::experiment::{EXP_MIN, EXP_NAME, EXP_REPS, EXP_SEED, EXP_WARM};
use crate::views::act_cx;
use crate::views::form::{self, Field, field};
use crate::views::rules::menu;

const SENSOR_STATS: [(&str, u8); 4] = [
    ("promedio", 0),
    ("mínimo", 1),
    ("máximo", 2),
    ("al final", 3),
];

fn sensor_kind(stat: u8, sensor_id: brew_core::ElementId) -> ResponseKind {
    match stat {
        1 => ResponseKind::SensorMin { sensor_id },
        2 => ResponseKind::SensorMax { sensor_id },
        3 => ResponseKind::SensorFinal { sensor_id },
        _ => ResponseKind::SensorMean { sensor_id },
    }
}

fn ambient(e: &Experiment) -> Option<f64> {
    e.overrides.iter().find_map(|o| match o {
        Override::Ambient { celsius } => Some(*celsius),
        _ => None,
    })
}

pub fn experiments_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::EditRules);
    let busy = w.experiments.job.is_some();
    let Some(d) = w.experiments.draft.as_ref() else {
        return div().p_4().child("Nada que mostrar.").into_any_element();
    };
    let saved = p.experiments.get(&d.id).is_some();
    let list = form::section("Experimentos", "Elige uno para verlo o editarlo.", cx).child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(p.experiments.list.iter().map(|e| {
                let id = e.id.clone();
                Button::new(format!("exp-{}", e.id), e.name.clone())
                    .variant(if e.id == d.id {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .on_click(act_cx(this, move |w, cx| {
                        w.pick_experiment(Some(id.clone()), cx)
                    }))
            }))
            .child(
                Button::new("exp-nuevo", "Experimento nuevo")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.pick_experiment(None, cx))),
            ),
    );
    let f = |key, label, unit| Field::new(key, unit, label);
    let start = d
        .start_sequence
        .as_ref()
        .and_then(|s| p.sequence(s))
        .map_or("ninguna".to_string(), |s| s.name.clone());
    let definition = form::section(
        "Definición",
        "Cada réplica corre el proyecto desde cero con su propia semilla, sin la ventana. Lo que \
         pasa durante el calentamiento no se mide.",
        cx,
    )
    .child(
        form::grid("exp-campos").children(
            [
                f(EXP_NAME, "Nombre", "").required(),
                f(EXP_REPS, "Réplicas", "").required(),
                f(EXP_SEED, "Semilla base", ""),
                f(EXP_MIN, "Duración de cada réplica", "min").required(),
                f(EXP_WARM, "Calentamiento", "min"),
            ]
            .iter()
            .map(|x| field(w, x, None, &[], cx)),
        ),
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu(
                "exp-semillas",
                format!("Semillas: {}", d.seeds.label()),
                [SeedMode::Common, SeedMode::Independent].map(|m| (m, m.label().to_string())),
                can,
                this,
                |w, m, _| w.change_experiment(|e| e.seeds = m),
            ))
            .child(menu(
                "exp-secuencia",
                format!("Secuencia al inicio: {start}"),
                std::iter::once((None, "Ninguna".to_string())).chain(
                    p.sequences
                        .iter()
                        .map(|s| (Some(s.id.clone()), s.name.clone())),
                ),
                can,
                this,
                |w, s, _| w.change_experiment(|e| e.start_sequence = s),
            ))
            .child(menu(
                "exp-ambiente",
                format!(
                    "Ambiente: {}",
                    ambient(d).map_or("el del proyecto".to_string(), |c| format!("{c:.0} °C"))
                ),
                std::iter::once((None, "El del proyecto".to_string())).chain(
                    [5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0]
                        .map(|c| (Some(c), format!("{c:.0} °C"))),
                ),
                can,
                this,
                |w, c: Option<f64>, _| {
                    w.change_experiment(|e| {
                        e.overrides
                            .retain(|o| !matches!(o, Override::Ambient { .. }));
                        if let Some(celsius) = c {
                            e.overrides.push(Override::Ambient { celsius });
                        }
                    })
                },
            )),
    );
    let rows = d.responses.iter().enumerate().map(|(i, r)| {
        let stat = r.sensor().map(|id| {
            let id = id.clone();
            menu(
                ("exp-estad", i),
                "Cambiar",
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
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(div().flex_1().child(r.label(p)))
            .children(stat)
            .child(
                Button::new(("exp-quitar-var", i), "Quitar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, move |w, _| {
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
                .map(|(i, st)| (i, format!("{} · {}", i + 1, st.label)))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let push = |k: ResponseKind| {
        move |w: &mut PlantWindow| w.change_experiment(|e| e.responses.push(k.clone()))
    };
    let adders = div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(menu(
            "exp-agregar",
            "Agregar indicador",
            ResponseKind::PLAIN.map(|k| {
                let t = k.label(p);
                (k, t)
            }),
            can,
            this,
            move |w, k, _| push(k)(w),
        ))
        .child(menu(
            "exp-agregar-sensor",
            "Agregar sensor (promedio)",
            p.sensors.iter().map(|s| (s.id.clone(), s.tag.clone())),
            can,
            this,
            |w, id, _| {
                w.change_experiment(|e| {
                    e.responses.push(ResponseKind::SensorMean { sensor_id: id })
                })
            },
        ))
        .child(menu(
            "exp-agregar-paso",
            "Agregar contador de paso",
            steps,
            can,
            this,
            |w, step, _| {
                w.change_experiment(|e| e.responses.push(ResponseKind::NodeEntered { step }))
            },
        ))
        .child(menu(
            "exp-agregar-material",
            "Agregar existencias",
            p.inventory
                .materials
                .iter()
                .map(|m| (m.id.clone(), m.name.clone())),
            can,
            this,
            |w, id, _| {
                w.change_experiment(|e| e.responses.push(ResponseKind::Stock { material_id: id }))
            },
        ));
    let responses = form::section(
        "Variables a medir",
        "Cada una da un valor por réplica; el resumen va abajo.",
        cx,
    )
    .children(rows)
    .child(adders);
    let why = problems(p, d);
    let actions = vec![
        Button::new("exp-guardar", "Guardar")
            .variant(ButtonVariant::Secondary)
            .disabled(!can || busy)
            .on_click(act_cx(this, |w, cx| {
                w.save_experiment(cx);
            }))
            .into_any_element(),
        Button::new("exp-quitar", "Quitar")
            .variant(ButtonVariant::Ghost)
            .disabled(!can || busy || !saved)
            .on_click(act_cx(this, |w, cx| w.remove_experiment(cx)))
            .into_any_element(),
    ];
    let mut body = vec![
        list.into_any_element(),
        definition.into_any_element(),
        responses.into_any_element(),
    ];
    body.push(results::run_section(w, plant, d, &why, this, cx));
    body.extend(results::results(w, plant, d, this, cx));
    form::page(
        "pagina-experimentos",
        format!("Experimentos · {}", d.name),
        "Réplicas con semillas distintas, intervalo de confianza del 95 % y corridas guardadas.",
        actions,
        body,
        cx,
    )
}
