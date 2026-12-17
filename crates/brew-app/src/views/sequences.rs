//! Secuencias: ejecutar, pausar, continuar y abortar, y un editor de la lista de pasos.

use brew_core::{Command, Plant, RunStatus, Step};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use super::act;
use crate::app::{PlantWindow, next_on_fail};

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
    let panel = div()
        .id("secuencias")
        .flex()
        .flex_col()
        .gap_2()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div().flex().flex_wrap().gap_1().children(picker).child(
                Button::new("nueva-secuencia", "Nueva")
                    .variant(ButtonVariant::Ghost)
                    .disabled(busy)
                    .on_click(act(&this, |w| w.new_sequence())),
            ),
        );
    let Some(seq) = current else {
        return panel.child(
            div()
                .text_sm()
                .text_color(colors.fg_muted)
                .child("El proyecto no tiene secuencias."),
        );
    };
    let running_here = run.filter(|r| r.sequence_id == seq.id);
    let status = running_here.map_or("Detenida".to_string(), |r| {
        format!(
            "{} · paso {} de {} · {:.0} s",
            r.status.label(),
            r.step + 1,
            seq.steps.len(),
            r.step_elapsed_s
        )
    });
    let start_id = seq.id.clone();
    let status_of = running_here.map(|r| r.status);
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
            Button::new("continuar", "Continuar")
                .disabled(status_of != Some(RunStatus::WaitingOperator))
                .on_click(act(&this, |w| w.run(Command::ContinueSequence))),
        )
        .child(
            Button::new("abortar", "Abortar")
                .variant(ButtonVariant::Danger)
                .disabled(!busy)
                .on_click(act(&this, |w| w.run(Command::AbortSequence))),
        );
    let active_step = running_here.filter(|r| !r.status.is_over()).map(|r| r.step);
    let steps: Vec<AnyElement> = seq
        .steps
        .iter()
        .enumerate()
        .map(|(i, step)| step_row(i, step, active_step == Some(i), busy, plant, &this, cx))
        .collect();
    panel
        .child(Heading::h4(seq.name.clone()))
        .child(div().text_sm().child(status))
        .child(controls)
        .children(steps)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("paso-encender", "+ Encender elegido")
                        .variant(ButtonVariant::Ghost)
                        .disabled(busy)
                        .on_click(act(&this, |w| w.add_switch_step(true))),
                )
                .child(
                    Button::new("paso-apagar", "+ Apagar elegido")
                        .variant(ButtonVariant::Ghost)
                        .disabled(busy)
                        .on_click(act(&this, |w| w.add_switch_step(false))),
                )
                .child(
                    Button::new("paso-esperar", "+ Esperar 60 s")
                        .variant(ButtonVariant::Ghost)
                        .disabled(busy)
                        .on_click(act(&this, |w| w.add_wait_step(60.0))),
                ),
        )
}

fn step_row(
    i: usize,
    step: &Step,
    active: bool,
    busy: bool,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let tag = |id: &brew_core::ElementId| {
        plant
            .project
            .equipment(id)
            .map_or(id.0.clone(), |e| e.tag.clone())
    };
    let actions: Vec<String> = step
        .actions
        .iter()
        .map(|a| {
            format!(
                "{} {}",
                if a.turn_on { "encender" } else { "apagar" },
                tag(&a.equipment_id)
            )
        })
        .collect();
    let advance: Vec<String> = step
        .advance
        .iter()
        .map(|c| c.describe(&plant.project))
        .collect();
    let limit = if step.timeout_s > 0.0 {
        format!("máx. {:.0} s", step.timeout_s)
    } else {
        "sin límite".into()
    };
    let edit = |key: &str, label: String, f: fn(&mut Vec<Step>, usize)| {
        Button::new(format!("{key}-{i}"), label)
            .variant(ButtonVariant::Ghost)
            .disabled(busy)
            // El paso pudo desaparecer (deshacer) entre el dibujo y el clic.
            .on_click(act(this, move |w| {
                w.change_sequence(|s| {
                    if i < s.steps.len() {
                        f(&mut s.steps, i)
                    }
                })
            }))
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .rounded_sm()
        .border_1()
        .border_color(if active { colors.accent } else { colors.border })
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(format!(
            "{}. {}",
            i + 1,
            step.label
        )))
        .children((!actions.is_empty()).then(|| {
            div()
                .text_sm()
                .child(format!("Hace: {}", actions.join(", ")))
        }))
        .child(div().text_sm().child(format!(
            "Avanza si: {}",
            if advance.is_empty() {
                "de inmediato".into()
            } else {
                advance.join(" y ")
            }
        )))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .text_sm()
                .child(div().text_color(colors.fg_muted).child(limit))
                .child(edit("menos", "−60 s".into(), |s, i| {
                    s[i].timeout_s = (s[i].timeout_s - 60.0).max(0.0)
                }))
                .child(edit("mas", "+60 s".into(), |s, i| s[i].timeout_s += 60.0))
                .child(edit(
                    "falla",
                    format!("Si falla: {}", step.on_fail.label()),
                    |s, i| s[i].on_fail = next_on_fail(s[i].on_fail),
                ))
                .child(edit("subir", "Subir".into(), |s, i| {
                    s.swap(i, i.saturating_sub(1))
                }))
                .child(edit("quitar", "Quitar".into(), |s, i| {
                    s.remove(i);
                })),
        )
        .into_any_element()
}
