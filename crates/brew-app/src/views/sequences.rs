//! Panel de secuencias: elegir, ejecutar, pausar, continuar o autorizar y abortar, el estado y
//! el paso en curso. La edición está en el editor de diagrama (su propia ventana).

use brew_core::{Command, Plant, RunStatus};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use super::{act, act_cx};
use crate::app::PlantWindow;

pub fn sequences(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let run = plant.run();
    let busy = run.is_some_and(|r| !r.status.is_over());
    let current = w.current_sequence();
    let picker = plant.project.sequences.iter().map(|s| {
        let id = s.id.clone();
        let chosen = current.is_some_and(|c| c.id == s.id);
        Button::new(format!("elegir-{}", s.id), s.name.clone())
            .variant(if chosen {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .on_click(act(&this, move |w| w.pick_sequence(id.clone())))
    });
    let open_id = current.map(|s| s.id.clone());
    let panel = div()
        .id("secuencias")
        .flex()
        .flex_col()
        .gap_2()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            Button::new("abrir-editor", "Abrir editor de secuencias")
                .icon(IconName::Workflow)
                .variant(ButtonVariant::Outline)
                .on_click(act_cx(&this, move |w, cx| {
                    w.open_sequence_editor(open_id.clone(), cx)
                })),
        )
        .child(div().flex().flex_wrap().gap_1().children(picker));
    let Some(seq) = current else {
        return panel.child(
            div()
                .text_sm()
                .text_color(colors.fg_muted)
                .child("El proyecto no tiene secuencias. Créalas en el editor."),
        );
    };
    let running_here = run.filter(|r| r.sequence_id == seq.id);
    let status = running_here.map_or("Detenida".to_string(), |r| {
        format!(
            "{} · paso {} de {} · {:.0} s",
            r.status.label(),
            (r.step + 1).min(seq.steps.len()),
            seq.steps.len(),
            r.step_elapsed_s
        )
    });
    let start_id = seq.id.clone();
    let status_of = running_here.map(|r| r.status);
    let authorize = status_of == Some(RunStatus::WaitingAuthorization);
    let controls = div()
        .flex()
        .flex_wrap()
        .gap_1()
        .child(
            Button::new("ejecutar", "Ejecutar")
                .variant(ButtonVariant::Primary)
                .disabled(busy)
                .on_click(act(&this, move |w| {
                    w.run(Command::StartSequence {
                        sequence_id: start_id.clone(),
                    })
                })),
        )
        .child(match status_of {
            Some(RunStatus::Paused) => Button::new("pausar", "Reanudar")
                .on_click(act(&this, |w| w.run(Command::ResumeSequence))),
            _ => Button::new("pausar", "Pausar")
                .disabled(status_of != Some(RunStatus::Running))
                .on_click(act(&this, |w| w.run(Command::PauseSequence))),
        })
        .child(
            Button::new(
                "continuar",
                if authorize { "Autorizar" } else { "Continuar" },
            )
            .disabled(!authorize && status_of != Some(RunStatus::WaitingOperator))
            .on_click(act(&this, |w| w.run(Command::ContinueSequence))),
        )
        .child(
            Button::new("abortar", "Abortar")
                .variant(ButtonVariant::Danger)
                .disabled(!busy)
                .on_click(act(&this, |w| w.run(Command::AbortSequence))),
        );
    // Paso a paso, con el estado de cada uno por el historial de la ejecución.
    let steps = super::step_row::step_order(seq)
        .into_iter()
        .map(|i| super::step_row::step_row(plant, seq, running_here, i, cx));
    let live = status_of.is_some_and(|s| matches!(s, RunStatus::Running | RunStatus::Paused));
    let force = if w.step_confirm {
        div()
            .flex()
            .items_center()
            .gap_1()
            .text_sm()
            .child(
                div()
                    .text_color(colors.warning)
                    .child("¿Dar por cumplido el paso en curso?"),
            )
            .child(
                Button::new("confirmar-forzar-paso", "Forzar")
                    .variant(ButtonVariant::Primary)
                    .on_click(act(&this, |w| {
                        w.step_confirm = false;
                        w.run(Command::ForceStep);
                    })),
            )
            .child(
                Button::new("cancelar-forzar-paso", "Cancelar")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(&this, |w| w.step_confirm = false)),
            )
    } else {
        div().child(
            Button::new("forzar-paso", "Forzar paso")
                .variant(ButtonVariant::Ghost)
                .disabled(!live)
                .on_click(act(&this, |w| w.step_confirm = true)),
        )
    };
    panel
        .child(Heading::h4(seq.name.clone()))
        .child(div().text_sm().child(status))
        .child(controls)
        .child(force)
        .children(steps)
}
