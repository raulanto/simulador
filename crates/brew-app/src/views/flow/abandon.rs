//! Fila máxima (*balk*) y paciencia (*renege*) de un Process: quien no cabe o se cansa de
//! esperar sale por «No», o se va si el nodo no tiene «No».

use brew_core::{Distribution, ElementId, StepParams};
use ely_gpui_component::forms::Choice;
use gpui::{App, Entity, ParentElement};

use super::fields::{choose, hint, number};
use crate::app::sequence_window::SequenceWindow;

pub(super) fn abandon(
    p: &StepParams,
    this: &Entity<SequenceWindow>,
    id: &ElementId,
    cx: &App,
) -> gpui::Div {
    let limit = p.queue_limit;
    let patience = match p.patience {
        None => "-",
        Some(Distribution::Fixed(_)) => "fija",
        Some(_) => "exponencial",
    };
    let mean = p.patience.map_or(600.0, |d| d.mean());
    gpui::div()
        .child(choose(
            "fila",
            "Fila",
            vec![
                Choice::new("-", "Sin límite"),
                Choice::new("max", "Con máximo"),
            ],
            if limit.is_some() { "max" } else { "-" }.into(),
            (this, id),
            |s, v| s.params.queue_limit = (v == "max").then_some(s.params.queue_limit.unwrap_or(10)),
        ))
        .children(limit.map(|l| {
            number(
                "fila-max",
                "En fila, máximo",
                f64::from(l),
                (0.0, 1000.0, 1.0),
                "esperando",
                (this, id),
                |s, v| s.params.queue_limit = Some(v.max(0.0) as u32),
            )
        }))
        .child(choose(
            "paciencia",
            "Paciencia",
            vec![
                Choice::new("-", "Espera lo que sea"),
                Choice::new("exponencial", "Exponencial"),
                Choice::new("fija", "Fija"),
            ],
            patience.into(),
            (this, id),
            move |s, v| {
                s.params.patience = match v.as_str() {
                    "fija" => Some(Distribution::Fixed(mean)),
                    "exponencial" => Some(Distribution::Exponential { mean }),
                    _ => None,
                }
            },
        ))
        .children(p.patience.map(|d| {
            let fixed = matches!(d, Distribution::Fixed(_));
            number(
                "paciencia-media",
                if fixed { "Paciencia" } else { "Paciencia media" },
                mean,
                (1.0, 1e6, 10.0),
                "s",
                (this, id),
                move |s, v| {
                    s.params.patience = Some(if fixed {
                        Distribution::Fixed(v)
                    } else {
                        Distribution::Exponential { mean: v }
                    })
                },
            )
        }))
        .child(hint(
            "Quien no cabe en la fila o se cansa de esperar sale por «No» (o se va). Las cuenta Estadísticas › Colas.",
            cx,
        ))
}
