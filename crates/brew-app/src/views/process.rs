//! Vista «Proceso» del panel derecho: las etapas del proyecto paso a paso, en vertical. La
//! actual va abierta con sus condiciones de salida (cumplida o falta, con el motivo), la
//! secuencia de la etapa y «Forzar siguiente»; las demás traen «Forzar…» con confirmación en
//! línea. Reemplaza a la franja de proceso que estaba bajo la barra de título.

use brew_core::{Command, Plant, Stage, StageDef};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    motion::ProgressBar,
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use super::{act, act_cx};
use crate::app::PlantWindow;
use crate::app::right::RightView;
use crate::app::session::clock;

/// La etapa y el avance en una línea (indicador de la barra de título).
pub fn stage_summary(plant: &Plant) -> String {
    let (met, total) = plant.stage_progress();
    let head = plant.project.stage_text(plant.stage);
    match plant.stage_blocker() {
        Some(reason) => format!("{head} · {met} de {total} condiciones · falta: {reason}"),
        None if total == 0 => format!("{head} · sin condiciones de salida"),
        None => format!("{head} · {met} de {total} condiciones"),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Done,
    Now,
    Ahead,
}

pub fn process(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let defs = &plant.project.stage_defs;
    let at = plant.project.stage_position(plant.stage).unwrap_or(0);
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .child(Heading::h4("Proceso"))
        .child(
            Button::new("editar-etapas", "Etapas…")
                .variant(ButtonVariant::Ghost)
                .icon(IconName::Settings)
                .on_click(act_cx(&this, |w, cx| w.open_stages(cx))),
        );
    let steps = defs.iter().enumerate().map(|(i, d)| {
        let mark = match i.cmp(&at) {
            std::cmp::Ordering::Less => Mark::Done,
            std::cmp::Ordering::Equal => Mark::Now,
            std::cmp::Ordering::Greater => Mark::Ahead,
        };
        step(w, plant, &this, d, i, mark, i + 1 == defs.len(), cx)
    });
    div()
        .id("vista-proceso")
        .flex()
        .flex_col()
        .gap_2()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(head)
        .when(defs.is_empty(), |d| {
            d.child(
                div()
                    .text_sm()
                    .text_color(cx.theme().colors.fg_muted)
                    .child("El proyecto no tiene etapas. Defínelas en «Etapas…»."),
            )
        })
        .child(div().flex().flex_col().children(steps))
}

/// Un paso: el círculo con su número y la línea hacia el siguiente, y a la derecha el nombre,
/// el estado y, si es la actual, su detalle.
#[allow(
    clippy::too_many_arguments,
    reason = "una fila de la lista con su contexto"
)]
fn step(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    d: &StageDef,
    i: usize,
    mark: Mark,
    last: bool,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let tone = match mark {
        Mark::Done => colors.success,
        Mark::Now => colors.accent,
        Mark::Ahead => colors.fg_muted,
    };
    let dot = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(24.0))
        .rounded_full()
        .border_2()
        .border_color(tone)
        .text_xs()
        .when(mark == Mark::Now, |d| d.bg(tone).text_color(colors.bg))
        .when(mark != Mark::Now, |d| d.text_color(tone))
        .child(if mark == Mark::Done {
            "✓".to_string()
        } else {
            (i + 1).to_string()
        });
    let rail = div()
        .flex()
        .flex_col()
        .items_center()
        .flex_none()
        .w(px(24.0))
        .child(dot)
        .when(!last, |r| {
            r.child(
                div()
                    .w(px(2.0))
                    .flex_1()
                    .min_h(px(12.0))
                    .bg(if mark == Mark::Done {
                        colors.success
                    } else {
                        colors.border
                    }),
            )
        });
    let state = match mark {
        Mark::Done => "hecha".to_string(),
        Mark::Now => format!("en curso · {}", clock(plant.stage_elapsed_s())),
        Mark::Ahead if !d.can_force => "pendiente · no se fuerza".into(),
        Mark::Ahead => "pendiente".into(),
    };
    let title = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(
            div()
                .min_w_0()
                .truncate()
                .when(mark == Mark::Now, |t| {
                    t.font_weight(gpui::FontWeight::SEMIBOLD)
                })
                .when(mark == Mark::Ahead, |t| t.text_color(colors.fg_muted))
                .child(format!("{} · {}", d.code, d.name)),
        )
        .child(div().flex_none().text_xs().text_color(tone).child(state));
    let body = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_1()
        .pb_3()
        .child(title)
        .when(mark == Mark::Now, |b| b.child(current(plant, this, d, cx)))
        .when(mark != Mark::Now && d.can_force, |b| {
            b.child(force(w, this, d.id, &d.code, cx))
        });
    div()
        .flex()
        .gap_2()
        .child(rail)
        .child(body)
        .into_any_element()
}

/// Detalle de la etapa en curso: avance, condiciones, secuencia de la etapa y forzar la
/// siguiente.
fn current(plant: &Plant, this: &Entity<PlantWindow>, d: &StageDef, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let (met, total) = plant.stage_progress();
    let progress = if total == 0 {
        0.0
    } else {
        met as f32 / total as f32
    };
    let checks = plant.stage_checklist().into_iter().map(|(text, ok)| {
        let (sign, tone) = match &ok {
            Ok(()) => ("✓", colors.success),
            Err(_) => ("○", colors.warning),
        };
        div()
            .flex()
            .gap_2()
            .text_sm()
            .child(div().flex_none().text_color(tone).child(sign))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(text)
                    .children(ok.err().map(|why| {
                        div()
                            .text_xs()
                            .text_color(colors.fg_muted)
                            .child(format!("falta: {why}"))
                    })),
            )
    });
    // Lo que no es una condición de salida (materiales de la siguiente) también detiene.
    let extra = plant
        .stage_blocker()
        .filter(|_| met == total && total > 0)
        .map(|why| {
            div()
                .text_xs()
                .text_color(colors.warning)
                .child(format!("falta: {why}"))
        });
    let seq = d.sequence.as_ref().map(|id| {
        let name = plant
            .project
            .sequence(id)
            .map_or(id.0.clone(), |s| s.name.clone());
        let status = plant
            .run()
            .filter(|r| &r.sequence_id == id)
            .map_or("sin correr".to_string(), |r| {
                format!("{} · paso {}", r.status.label(), r.step + 1)
            });
        let open = id.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .text_sm()
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(format!("Secuencia: {name} · {status}")),
            )
            .child(
                Button::new("ver-secuencia-etapa", "Ver")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(this, move |w| {
                        w.pick_sequence(open.clone());
                        w.right = RightView::Sequences;
                    })),
            )
    });
    let next = plant
        .project
        .next_stage(plant.stage)
        .filter(|s| plant.project.stage_def(*s).is_some_and(|d| d.can_force));
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .when(!d.description.is_empty(), |b| {
            b.child(
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child(d.description.clone()),
            )
        })
        .child(ProgressBar::new("avance-etapa", progress))
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(if total == 0 {
                    "Sin condiciones de salida: avanza solo si se fuerza".to_string()
                } else {
                    format!("{met} de {total} condiciones de salida")
                }),
        )
        .children(checks)
        .children(extra)
        .children(seq)
        .children(next.map(|stage| {
            Button::new(
                "forzar",
                format!("Forzar siguiente: {}", plant.project.stage_code(stage)),
            )
            .icon(IconName::ChevronRight)
            .variant(ButtonVariant::Outline)
            .on_click(act(this, move |w| w.run(Command::ForceStage { stage })))
        }))
        .into_any_element()
}

/// «Forzar…» a una etapa que no es la siguiente: el primer clic pide confirmar en línea.
fn force(
    w: &PlantWindow,
    this: &Entity<PlantWindow>,
    stage: Stage,
    code: &str,
    cx: &App,
) -> AnyElement {
    let id = stage.0;
    if w.force_confirm != Some(stage) {
        return div()
            .child(
                Button::new(("forzar-a", id as usize), "Forzar…")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(this, move |w| w.force_confirm = Some(stage))),
            )
            .into_any_element();
    }
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_sm()
        .child(
            div()
                .text_color(cx.theme().colors.warning)
                .child(format!("¿Forzar a {code}? Queda en la bitácora.")),
        )
        .child(
            Button::new(("confirmar-forzar", id as usize), "Forzar")
                .variant(ButtonVariant::Primary)
                .on_click(act(this, move |w| {
                    w.force_confirm = None;
                    w.run(Command::ForceStage { stage });
                })),
        )
        .child(
            Button::new(("cancelar-forzar", id as usize), "Cancelar")
                .variant(ButtonVariant::Ghost)
                .on_click(act(this, |w| w.force_confirm = None)),
        )
        .into_any_element()
}
