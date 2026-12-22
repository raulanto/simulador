//! La corrida: Ejecutar (guarda y corre), o el avance de la que está en marcha con réplicas
//! hechas, hilos, tiempo que falta y Cancelar; lo que impide correr va en un aviso.

use brew_core::experiment::Experiment;
use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    feedback::{Callout, InlineMessage},
    motion::ProgressBar,
    primitives::{IconName, Severity},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{act, act_cx, form};

fn clock(s: f64) -> String {
    let s = s.round() as u64;
    if s >= 3600 {
        format!("{} h {:02} min", s / 3600, s % 3600 / 60)
    } else if s >= 60 {
        format!("{} min {:02} s", s / 60, s % 60)
    } else {
        format!("{s} s")
    }
}

pub fn run_section(
    w: &PlantWindow,
    plant: &Plant,
    d: &Experiment,
    why: &[(&'static str, String)],
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let can = plant.can(&w.user, Permission::OperateEquipment)
        && plant.can(&w.user, Permission::EditRules);
    let section = form::section(
        "Corrida",
        "Ejecutar guarda la definición y corre las réplicas en hilos aparte: la ventana sigue \
         libre y su simulación no se toca.",
        cx,
    );
    let section = match w.experiments.job.as_ref() {
        Some(j) => {
            let (done, total) = (j.done(), j.experiment.replications as usize);
            let left = j.remaining_s().map_or("calculando…".to_string(), |s| {
                format!("faltan ~{}", clock(s))
            });
            let mine = j.experiment.id == d.id;
            section
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .text_sm()
                                        .child(div().flex_1().child(format!(
                                            "«{}» · {done} de {total} réplicas",
                                            j.experiment.name
                                        )))
                                        .child(
                                            div()
                                                .text_color(colors.fg_muted)
                                                .child(format!("{} hilos · {left}", j.workers)),
                                        ),
                                )
                                .child(ProgressBar::new(
                                    "exp-avance",
                                    done as f32 / total.max(1) as f32,
                                )),
                        )
                        .child(
                            Button::new("exp-cancelar", "Cancelar")
                                .icon(IconName::Square)
                                .variant(ButtonVariant::Danger)
                                .on_click(act(this, |w| w.cancel_experiment())),
                        ),
                )
                .children((!j.failed.is_empty()).then(|| {
                    InlineMessage::new(
                        Severity::Warning,
                        format!("{} réplicas con error", j.failed.len()),
                    )
                }))
                .children((!mine).then(|| {
                    div()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child("Corre otro experimento; este espera a que termine.")
                }))
        }
        None => section.child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    Button::new(
                        "exp-ejecutar",
                        format!("Ejecutar {} réplicas", d.replications),
                    )
                    .icon(IconName::Play)
                    .variant(ButtonVariant::Primary)
                    .disabled(!can || !why.is_empty())
                    .on_click(act_cx(this, |w, cx| w.run_draft(cx))),
                )
                .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                    "{} min simulados por réplica, {} medidos",
                    super::num(d.duration_s / 60.0),
                    super::num((d.duration_s - d.warmup_s).max(0.0) / 60.0)
                ))),
        ),
    };
    section
        .children((!why.is_empty()).then(|| {
            Callout::new(Severity::Warning)
                .title("Antes de correr")
                .children(
                    why.iter()
                        .map(|(_, m)| div().text_sm().child(format!("• {m}"))),
                )
        }))
        .children(
            w.status
                .clone()
                .map(|s| InlineMessage::new(Severity::Info, s)),
        )
        .into_any_element()
}
