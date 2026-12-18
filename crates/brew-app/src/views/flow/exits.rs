//! Salidas del nodo: a dónde sigue por «Sí» y por «No», tiempo máximo (campo y deslizador),
//! qué hacer si falla y, según eso, cuántos reintentos o a qué nodo ir.

use brew_core::{ElementId, Next, OnFail, Sequence, Step, StepKind};
use ely_gpui_component::forms::{Choice, NumberInput, Select, Slider, Stepper};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::layout;
use super::node::{pick, row, section, set};
use crate::app::sequence_window::SequenceWindow;

/// Destinos posibles de una flecha: los otros nodos y «Fin».
fn targets(seq: &Sequence, me: &ElementId) -> Vec<Choice> {
    seq.steps
        .iter()
        .filter(|s| &s.id != me)
        .map(|s| Choice::new(s.id.0.clone(), s.label.clone()))
        .chain([Choice::new(layout::END, "Fin")])
        .collect()
}

pub fn failure(
    seq: &Sequence,
    step: &Step,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let id = &step.id;
    let i = seq.index_of(id).unwrap_or(0);
    let key = |t: Option<usize>| t.map_or(layout::END.to_string(), |j| seq.steps[j].id.0.clone());
    let to = |v: String| (v != layout::END).then(|| ElementId::new(v));
    let yes = Select::new("siguiente", targets(seq, id))
        .selected(key(seq.next_index(i)))
        .on_change(pick(this, id, move |s, v| {
            s.next = to(v).map_or(Next::End, Next::To)
        }));
    let no = Select::new("rama-no", targets(seq, id))
        .selected(key(seq.fail_index(i)))
        .on_change(pick(this, id, move |s, v| s.fail_to = to(v)));
    let decision = step.kind == StepKind::Decision;
    let mut out = section("Salidas", cx).child(
        row()
            .child(
                div()
                    .w_24()
                    .text_sm()
                    .child(if decision { "Sí →" } else { "Sigue →" }),
            )
            .child(div().flex_1().child(yes)),
    );
    if decision {
        return out.child(
            row()
                .child(div().w_24().text_sm().child("No →"))
                .child(div().flex_1().child(no)),
        );
    }
    let timeout = step.timeout_s;
    out = out
        .child(
            row()
                .child(div().w_24().text_sm().child("Tiempo máx."))
                .child(
                    div().flex_1().child(
                        NumberInput::new("tiempo-max", timeout)
                            .range(0.0, 86_400.0)
                            .step(30.0)
                            .suffix("s")
                            .on_commit(set(this, id, |s, v: f64| s.timeout_s = v.max(0.0))),
                    ),
                ),
        )
        .child(
            Slider::new("tiempo-slider", timeout.min(3600.0))
                .range(0.0, 3600.0)
                .step(30.0)
                .on_change(set(this, id, |s, v: f64| s.timeout_s = v)),
        )
        .child(
            row().child(div().w_24().text_sm().child("Si falla")).child(
                div().flex_1().child(
                    Select::new(
                        "si-falla",
                        OnFail::ALL.map(|f| Choice::new(format!("{f:?}"), f.label())),
                    )
                    .selected(format!("{:?}", step.on_fail))
                    .on_change(pick(this, id, |s, v| {
                        if let Some(f) = OnFail::ALL.into_iter().find(|f| format!("{f:?}") == v) {
                            s.on_fail = f;
                        }
                    })),
                ),
            ),
        );
    match step.on_fail {
        OnFail::Retry => out.child(
            row()
                .child(div().w_24().text_sm().child("Reintentos"))
                .child(
                    Stepper::new("reintentos", f64::from(step.retries))
                        .range(0.0, 20.0)
                        .on_change(set(this, id, |s, v: f64| s.retries = v as u32)),
                ),
        ),
        OnFail::Goto => out.child(
            row()
                .child(div().w_24().text_sm().child("Ir a →"))
                .child(div().flex_1().child(no)),
        ),
        _ => out,
    }
}
