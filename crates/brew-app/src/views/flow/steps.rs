//! Panel «Paso a paso» del editor de secuencias, a la derecha del diagrama mientras la
//! secuencia corre (o al terminar, con cómo quedó): cada paso con su estado (como la vista del
//! panel derecho de la ventana principal), «Forzar paso» y «Saltar aquí», los dos con
//! confirmación en línea. Un clic en un paso lo elige en el diagrama.

use brew_core::{Command, Plant, RunStatus, Sequence, SequenceRun};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use super::on;
use crate::app::sequence_window::SequenceWindow;
use crate::views::step_row::{step_order, step_row};

/// Lo que espera el segundo clic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunConfirm {
    Force,
    Skip(usize),
}

pub fn steps(
    w: &SequenceWindow,
    plant: &Plant,
    seq: &Sequence,
    run: &SequenceRun,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let live = matches!(run.status, RunStatus::Running | RunStatus::Paused);
    let force = confirm_or(
        w.confirm == Some(RunConfirm::Force),
        "¿Dar por cumplido el paso en curso?",
        ("forzar-paso", "Forzar paso"),
        live,
        RunConfirm::Force,
        Command::ForceStep,
        this,
        cx,
    );
    let rows = step_order(seq).into_iter().map(|i| {
        let id = seq.steps[i].id.clone();
        let skip = (live && run.step != i).then(|| {
            confirm_or(
                w.confirm == Some(RunConfirm::Skip(i)),
                "¿Saltar a este paso?",
                ("saltar-aqui", "Saltar aquí"),
                true,
                RunConfirm::Skip(i),
                Command::SkipToStep { index: i },
                this,
                cx,
            )
        });
        div()
            .id(("paso-lista", i))
            .flex()
            .flex_col()
            .gap_1()
            .cursor_pointer()
            .on_click(on(this, move |w, _| w.node = Some(id.clone())))
            .child(step_row(plant, seq, Some(run), i, cx))
            .children(skip)
    });
    div()
        .id("paso-a-paso")
        .flex()
        .flex_col()
        .flex_none()
        .w(px(280.0))
        .min_h_0()
        .gap_2()
        .p_3()
        .overflow_y_scroll()
        .border_l_1()
        .border_color(colors.border)
        .child(Heading::h4("Paso a paso"))
        .child(
            div()
                .text_sm()
                .text_color(colors.fg_muted)
                .child(run.status.label()),
        )
        .child(force)
        .children(rows)
        .into_any_element()
}

/// Un botón que, al primer clic, pide confirmar en línea y, al segundo, manda la orden.
#[allow(
    clippy::too_many_arguments,
    reason = "botón con su confirmación y su orden"
)]
fn confirm_or(
    asking: bool,
    question: &'static str,
    (key, label): (&'static str, &'static str),
    enabled: bool,
    ask: RunConfirm,
    command: Command,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> AnyElement {
    let n = match ask {
        RunConfirm::Force => usize::MAX,
        RunConfirm::Skip(i) => i,
    };
    if !asking {
        return div()
            .child(
                Button::new((key, n), label)
                    .variant(ButtonVariant::Ghost)
                    .disabled(!enabled)
                    .on_click(on(this, move |w, _| w.confirm = Some(ask))),
            )
            .into_any_element();
    }
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .text_sm()
        .child(div().text_color(cx.theme().colors.warning).child(question))
        .child(
            Button::new(("confirmar", n), "Sí")
                .variant(ButtonVariant::Primary)
                .on_click(on(this, move |w, cx| {
                    w.confirm = None;
                    w.run(command.clone(), cx);
                })),
        )
        .child(
            Button::new(("cancelar", n), "Cancelar")
                .variant(ButtonVariant::Ghost)
                .on_click(on(this, |w, _| w.confirm = None)),
        )
        .into_any_element()
}
