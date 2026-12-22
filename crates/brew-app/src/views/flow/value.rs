//! Estadísticas del nodo (ADR 0008): la clase de su tiempo (valor agregado, sin valor, transfer,
//! espera, otro) y, en un Create, si las llegadas son fijas o exponenciales.

use brew_core::sequence::ValueClass;
use brew_core::{Distribution, ElementId, Step, StepParams};
use ely_gpui_component::forms::Choice;
use gpui::{App, Entity, ParentElement};

use super::fields::{choose, hint, number};
use super::node::section;
use crate::app::sequence_window::SequenceWindow;

/// Clase del tiempo que pasa la entidad en el paso; «según el tipo» la quita.
pub(super) fn value_class(step: &Step, this: &Entity<SequenceWindow>, cx: &App) -> gpui::Div {
    let auto = ValueClass::default_for(step.kind);
    let choices = std::iter::once(Choice::new(
        "-",
        format!("Según el tipo ({})", auto.label()),
    ))
    .chain(
        ValueClass::ALL
            .iter()
            .map(|c| Choice::new(format!("{c:?}"), c.label())),
    )
    .collect();
    let selected = step.params.value.map_or("-".into(), |c| format!("{c:?}"));
    section("Estadísticas", cx)
        .child(choose(
            "valor",
            "Tiempo cuenta como",
            choices,
            selected,
            (this, &step.id),
            |s, v| s.params.value = ValueClass::ALL.into_iter().find(|c| format!("{c:?}") == v),
        ))
        .child(hint(
            "Reparte el tiempo de cada entidad en el reporte de Estadísticas.",
            cx,
        ))
}

/// Llegadas de un Create: cada «Cada» exacto o exponenciales con esa media.
pub(super) fn arrivals(p: &StepParams, this: &Entity<SequenceWindow>, id: &ElementId) -> gpui::Div {
    let random = matches!(p.interarrival, Some(Distribution::Exponential { .. }));
    let mean = p.interarrival.map_or(p.interval_s, |d| d.mean());
    let mut out = gpui::div().child(choose(
        "llegadas",
        "Llegadas",
        vec![
            Choice::new("fijas", "Fijas, cada «Cada»"),
            Choice::new("exp", "Al azar (exponencial)"),
        ],
        if random { "exp" } else { "fijas" }.into(),
        (this, id),
        |s, v| {
            s.params.interarrival = (v == "exp").then(|| Distribution::Exponential {
                mean: s.params.interval_s.max(1.0),
            })
        },
    ));
    if random {
        out = out.child(number(
            "media-llegada",
            "Media entre llegadas",
            mean,
            (1.0, 864_000.0, 10.0),
            "s",
            (this, id),
            |s, v| s.params.interarrival = Some(Distribution::Exponential { mean: v.max(1.0) }),
        ));
    }
    out
}
