//! Un paso de la secuencia en la lista «paso a paso», igual en el panel derecho y en el editor:
//! ✓ hecho (×n si volvió), ▶ en curso con lo que espera, su tiempo y su límite, ✕ falló y
//! ○ pendiente. El estado sale del historial de la ejecución (`SequenceRun::mark`).

use brew_core::{Plant, Sequence, SequenceRun, StepMark};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{App, Div, ParentElement, Styled, div, prelude::FluentBuilder};

/// Los pasos por «Sí» desde el inicio y, después, los que solo se alcanzan por «No».
pub(crate) fn step_order(seq: &Sequence) -> Vec<usize> {
    let mut order: Vec<usize> = std::iter::successors(seq.start_index(), |i| seq.next_index(*i))
        .take(seq.steps.len())
        .collect();
    let rest: Vec<usize> = (0..seq.steps.len())
        .filter(|i| !order.contains(i))
        .collect();
    order.extend(rest);
    order
}

pub(crate) fn step_row(
    plant: &Plant,
    seq: &Sequence,
    run: Option<&SequenceRun>,
    i: usize,
    cx: &App,
) -> Div {
    let colors = &cx.theme().colors;
    let s = &seq.steps[i];
    let mark = run.map_or(StepMark::Pending, |r| r.mark(i));
    let (sign, tone, note) = match mark {
        StepMark::Failed => ("✕", colors.danger, "falló".to_string()),
        StepMark::Now(0) => ("▶", colors.accent, String::new()),
        StepMark::Now(n) => ("▶", colors.accent, format!("vuelta {}", n + 1)),
        StepMark::Done(1) => ("✓", colors.success, String::new()),
        StepMark::Done(n) => ("✓", colors.success, format!("×{n}")),
        StepMark::Pending => ("○", colors.fg_muted, String::new()),
    };
    let now = matches!(mark, StepMark::Now(_));
    let waits = now.then(|| {
        let until = s
            .advance
            .iter()
            .map(|c| c.describe(&plant.project))
            .collect::<Vec<_>>()
            .join(" y ");
        let elapsed = run.map_or(0.0, |r| r.step_elapsed_s);
        let limit = if s.timeout_s > 0.0 {
            format!(" de {:.0} s", s.timeout_s)
        } else {
            String::new()
        };
        div()
            .text_xs()
            .text_color(colors.fg_muted)
            .child(if until.is_empty() {
                format!("{elapsed:.0} s{limit}")
            } else {
                format!("espera: {until} · {elapsed:.0} s{limit}")
            })
    });
    div()
        .flex()
        .gap_2()
        .text_sm()
        .px_2()
        .py_1()
        .rounded_sm()
        .border_1()
        .border_color(if now { colors.accent } else { colors.border })
        .when(now, |d| d.bg(colors.surface))
        .child(div().flex_none().text_color(tone).child(sign))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(format!("{} · {}", s.kind.label(), s.label))
                .children(waits),
        )
        .when(!note.is_empty(), |d| {
            d.child(div().flex_none().text_xs().text_color(tone).child(note))
        })
}
