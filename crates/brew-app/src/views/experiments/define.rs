//! Definición del experimento en secciones plegables: General (réplicas, semillas, tiempos),
//! Escenario (secuencia al inicio, ambiente, potencia de equipos) y Variables a medir como chips.
//! Cada campo lleva su ayuda en el tooltip y el error del dominio debajo, mientras se escribe.

use brew_core::experiment::{Experiment, Override, SeedMode};
use brew_core::{ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    feedback::InlineMessage,
    layout::{Accordion, AccordionItem},
    primitives::{IconName, Severity, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::app::PlantWindow;
use crate::app::experiment::{EXP_MIN, EXP_NAME, EXP_REPS, EXP_SEED, EXP_WARM};
use crate::views::act;
use crate::views::form::{self, Field, field};
use crate::views::rules::menu;

fn ambient(e: &Experiment) -> Option<f64> {
    e.overrides.iter().find_map(|o| match o {
        Override::Ambient { celsius } => Some(*celsius),
        _ => None,
    })
}

const FIELDS: [Field; 5] = [
    Field::new(EXP_NAME, "name", "Nombre").required(),
    Field::new(EXP_REPS, "replications", "Réplicas")
        .required()
        .help("Cuántas veces corre el proyecto, cada una con su semilla. Más réplicas, intervalo más angosto (1 a 1000)."),
    Field::new(EXP_SEED, "", "Semilla base")
        .help("De ella salen las semillas de las réplicas: la misma base repite los mismos resultados."),
    Field::new(EXP_MIN, "duration", "Duración de cada réplica")
        .unit("min")
        .required()
        .help("Tiempo simulado de cada réplica."),
    Field::new(EXP_WARM, "warmup", "Calentamiento")
        .unit("min")
        .help("Lo que pasa antes no se mide: el arranque en frío no ensucia los promedios. Debe ser menor que la duración."),
];

fn general(
    w: &PlantWindow,
    d: &Experiment,
    why: &[(&'static str, String)],
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let seeds = {
        let this = this.clone();
        SegmentedControl::new(
            "exp-semillas",
            match d.seeds {
                SeedMode::Common => "comunes",
                SeedMode::Independent => "independientes",
            },
        )
        .segment("comunes", "Comunes", Some(IconName::Link))
        .segment("independientes", "Independientes", Some(IconName::Shuffle))
        .on_change(move |v, _, cx| {
            if !can {
                return;
            }
            let mode = if v.as_ref() == "comunes" {
                SeedMode::Common
            } else {
                SeedMode::Independent
            };
            this.update(cx, |w, cx| {
                w.change_experiment(|e| e.seeds = mode);
                cx.notify();
            });
        })
    };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(form::grid("exp-campos").children(FIELDS.iter().map(|f| field(w, f, None, why, cx))))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("exp-semillas-ayuda")
                        .text_sm()
                        .text_color(cx.theme().colors.fg_muted)
                        .tooltip(Tooltip::text(
                            "Comunes: dos experimentos con la misma base usan las mismas semillas \
                             por réplica, así la diferencia sale del escenario y no del azar. \
                             Independientes: cada experimento tiene las suyas.",
                        ))
                        .child("Semillas"),
                )
                .child(seeds),
        )
}

fn scenario(
    plant: &Plant,
    d: &Experiment,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let p = &plant.project;
    let start = d
        .start_sequence
        .as_ref()
        .and_then(|s| p.sequence(s))
        .map_or("ninguna".to_string(), |s| s.name.clone());
    let power = d.overrides.iter().enumerate().filter_map(|(i, o)| match o {
        Override::Power {
            equipment_id,
            watts,
        } => {
            let tag = p
                .equipment(equipment_id)
                .map_or(equipment_id.0.clone(), |e| e.tag.clone());
            Some(
                Button::new(("exp-potencia", i), format!("{tag}: {} W", num(*watts)))
                    .icon(IconName::X)
                    .variant(ButtonVariant::Secondary)
                    .disabled(!can)
                    .on_click(act(this, move |w| {
                        w.change_experiment(|e| {
                            e.overrides.remove(i);
                        })
                    })),
            )
        }
        _ => None,
    });
    let choices = p
        .equipment
        .iter()
        .filter_map(|e| e.power_w.filter(|w| *w > 0.0).map(|w| (e, w)))
        .flat_map(|(e, nominal)| {
            [0.5, 0.75, 1.25, 1.5].map(|f| {
                (
                    (e.id.clone(), nominal * f),
                    format!("{} al {:.0} % ({} W)", e.tag, f * 100.0, num(nominal * f)),
                )
            })
        });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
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
                ))
                .child(menu(
                    "exp-potencia-agregar",
                    "Cambiar potencia de un equipo",
                    choices,
                    can,
                    this,
                    |w, (equipment_id, watts): (ElementId, f64), _| {
                        w.change_experiment(|e| {
                            e.overrides.retain(|o| {
                                !matches!(o, Override::Power { equipment_id: x, .. } if *x == equipment_id)
                            });
                            e.overrides.push(Override::Power {
                                equipment_id,
                                watts,
                            });
                        })
                    },
                )),
        )
        .child(div().flex().flex_wrap().gap_2().children(power))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child("El escenario solo cambia las réplicas: el proyecto queda igual."),
        )
}

pub fn definition(
    w: &PlantWindow,
    plant: &Plant,
    d: &Experiment,
    why: &[(&'static str, String)],
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let errors = |f: &'static str| {
        why.iter()
            .filter(move |(k, _)| *k == f)
            .map(|(_, m)| InlineMessage::new(Severity::Danger, m.clone()))
    };
    let count = |f: &str| why.iter().filter(|(k, _)| *k == f).count();
    let titled = |t: &str, n: usize| {
        if n == 0 {
            t.to_string()
        } else {
            format!("{t} · {n} por corregir")
        }
    };
    let scenario_n = count("sequence") + count("overrides");
    let gen_n = why.len() - scenario_n - count("responses");
    Accordion::new("exp-definicion")
        .multiple()
        .first_open()
        .item(AccordionItem::new(titled("General", gen_n)).child(general(w, d, why, can, this, cx)))
        .item(
            AccordionItem::new(titled(
                &format!("Variables a medir · {}", d.responses.len()),
                count("responses"),
            ))
            .child(super::variables::responses(plant, d, can, this, cx))
            .children(errors("responses")),
        )
        .item(
            AccordionItem::new(titled("Escenario", scenario_n))
                .child(scenario(plant, d, can, this, cx))
                .children(errors("sequence"))
                .children(errors("overrides")),
        )
        .into_any_element()
}

use super::num;
