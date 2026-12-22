//! Resumen de experimentos en la barra lateral: la corrida en marcha y cada experimento con su
//! última media; el trabajo se hace en la pestaña «Experimentos».

use brew_core::Plant;
use ely_gpui_component::buttons::{Button, ButtonVariant};
use ely_gpui_component::feedback::EmptyState;
use ely_gpui_component::motion::ProgressBar;
use ely_gpui_component::primitives::IconName;
use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;
use crate::views::act_cx;

pub fn experiments_side(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let ex = &plant.project.experiments;
    let job = w.experiments.job.as_ref().map(|j| {
        let total = j.experiment.replications.max(1) as f32;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .text_sm()
            .child(format!(
                "Corriendo «{}»: {} de {}",
                j.experiment.name,
                j.done(),
                j.experiment.replications
            ))
            .children(j.remaining_s().map(|s| {
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child(format!("faltan ~{:.0} s", s))
            }))
            .child(ProgressBar::new("exp-lado-avance", j.done() as f32 / total))
    });
    let rows = ex.list.iter().map(|e| {
        let last = ex
            .runs_of(&e.id)
            .next()
            .map_or("sin corridas".to_string(), |r| {
                let first = r.summary.first().filter(|s| s.n > 0);
                format!(
                    "{} réplicas · {}",
                    r.values.len(),
                    first.map_or("—".into(), |s| format!(
                        "{}: {:.3} ± {:.3}",
                        e.responses
                            .first()
                            .map_or(String::new(), |k| k.label(&plant.project)),
                        s.mean,
                        s.half_width
                    ))
                )
            });
        let id = e.id.clone();
        div()
            .id(format!("exp-lado-{}", e.id))
            .flex()
            .flex_col()
            .p_2()
            .rounded_md()
            .cursor_pointer()
            .hover(|s| s.bg(colors.hover))
            .child(div().text_sm().child(e.name.clone()))
            .child(div().text_xs().text_color(colors.fg_muted).child(last))
            .on_click(act_cx(&this, move |w, cx| {
                w.pick_experiment(Some(id.clone()), cx);
                w.open_experiments(cx);
            }))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(job)
        .children(rows)
        .children(ex.list.is_empty().then(|| {
            EmptyState::new("exp-lado-vacio", IconName::Dices, "Sin experimentos")
                .body("Corre el proyecto muchas veces con semillas distintas.")
        }))
        .child(
            Button::new("exp-lado-abrir", "Abrir experimentos")
                .icon(IconName::ExternalLink)
                .variant(ButtonVariant::Secondary)
                .on_click(act_cx(&this, |w, cx| w.open_experiments(cx))),
        )
}
