//! La etapa actual entre las del proyecto, con el avance de sus condiciones de salida.

use brew_core::{Command, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Choice,
    motion::ProgressBar,
    navigation::Steps,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div, px};

use super::act;
use crate::app::PlantWindow;

/// La etapa y el avance en una línea, para la franja compacta.
pub fn summary(plant: &Plant) -> String {
    let (met, total) = plant.stage_progress();
    let head = plant.project.stage_text(plant.stage);
    match plant.stage_blocker() {
        Some(reason) => format!("{head} · {met} de {total} condiciones · falta: {reason}"),
        None if total == 0 => format!("{head} · sin condiciones de salida"),
        None => format!("{head} · {met} de {total} condiciones"),
    }
}

pub fn stage_bar(plant: &Plant, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let defs = &plant.project.stage_defs;
    let steps: Vec<Choice> = defs
        .iter()
        .map(|d| Choice::new(d.code.clone(), d.code.clone()))
        .collect();
    let at = plant.project.stage_position(plant.stage).unwrap_or(0);
    let (met, total) = plant.stage_progress();
    let progress = if total == 0 {
        0.0
    } else {
        met as f32 / total as f32
    };
    let detail = match plant.stage_blocker() {
        Some(reason) => format!("{met} de {total} condiciones · falta: {reason}"),
        None if total == 0 => "Sin condiciones de salida: avanza solo si se fuerza".into(),
        None => format!("{met} de {total} condiciones"),
    };
    let next = plant
        .project
        .next_stage(plant.stage)
        .filter(|s| plant.project.stage_def(*s).is_some_and(|d| d.can_force));
    div()
        .flex()
        .items_center()
        .gap_4()
        .px_3()
        .py_1()
        .child(
            div()
                .flex_shrink(1.0)
                .min_w(px(360.0))
                .w(px(720.0))
                .child(Steps::new("etapas", steps, at)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(220.0))
                .gap_1()
                .child(
                    div()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(plant.project.stage_text(plant.stage)),
                )
                .child(ProgressBar::new("avance-etapa", progress))
                .child(
                    div()
                        .text_sm()
                        .line_clamp(2)
                        .text_ellipsis()
                        .text_color(colors.fg_muted)
                        .child(detail),
                ),
        )
        .child(
            div().flex_none().child(
                Button::new("editar-etapas", "Etapas…")
                    .variant(ButtonVariant::Ghost)
                    .on_click(super::act_cx(&this, |w, cx| w.open_stages(cx))),
            ),
        )
        .children(next.map(|stage| {
            div().flex_none().child(
                Button::new(
                    "forzar",
                    format!("Forzar {}", plant.project.stage_code(stage)),
                )
                .variant(ButtonVariant::Outline)
                .on_click(act(&this, move |w| w.run(Command::ForceStage { stage }))),
            )
        }))
}
