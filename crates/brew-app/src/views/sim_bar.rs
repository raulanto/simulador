//! Grupo de la simulación en la barra superior: correr, velocidad, reiniciar y reloj.

use brew_core::{Mode, Plant};
use brew_sim::Speed;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton, ToggleGroup, ToggleItem},
    data_display::{Badge, Tone},
    primitives::IconName,
};
use gpui::{Entity, IntoElement, ParentElement, Styled, div};

use super::act;
use crate::app::PlantWindow;
use crate::app::session::{SEED, clock};

pub fn sim_controls(w: &PlantWindow, plant: &Plant, this: Entity<PlantWindow>) -> impl IntoElement {
    let real = plant.project.mode == Mode::Real;
    let (icon, tip) = if w.sim.running {
        (IconName::Pause, "Pausar la simulación")
    } else {
        (IconName::Play, "Iniciar la simulación")
    };
    let set_speed = this.clone();
    let speeds = Speed::ALL
        .iter()
        .fold(ToggleGroup::new("velocidad"), |g, s| {
            g.item(
                ToggleItem::new(s.label())
                    .label(s.label())
                    .tooltip(format!("{} s de simulación por segundo", s.factor())),
            )
        })
        .selected([w.sim.speed.label()])
        .on_change(move |values, _, cx| {
            let Some(speed) = values
                .first()
                .and_then(|v| Speed::ALL.into_iter().find(|s| s.label() == v.as_ref()))
            else {
                return;
            };
            set_speed.update(cx, |w, cx| {
                w.set_speed(speed);
                cx.notify();
            })
        });
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            IconButton::new("correr", icon)
                .variant(ButtonVariant::Primary)
                .tooltip(tip)
                .disabled(real)
                .on_click(act(&this, |w| w.toggle_running())),
        )
        .child(speeds)
        .child(
            IconButton::new("reiniciar", IconName::RotateCcw)
                .tooltip("Reiniciar: ollas vacías, todo apagado y etapa E0")
                .on_click(act(&this, |w| w.reset_simulation())),
        )
        .child(
            div()
                .px_1()
                .text_sm()
                .whitespace_nowrap()
                .child(format!("{} · semilla {SEED}", clock(w.sim.time_s()))),
        )
        .children(
            plant
                .emergency()
                .then(|| Badge::new("Paro activo").tone(Tone::Danger).dot()),
        )
}
