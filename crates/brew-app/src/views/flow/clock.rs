//! Reloj de la simulación en el editor: correr o pausar, velocidad y un paso, sobre la misma
//! sesión que la ventana principal (no hay un reloj aparte).

use brew_sim::Speed;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton, ToggleGroup, ToggleItem},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::on;
use crate::app::sequence_window::SequenceWindow;
use crate::app::session::clock as hms;

pub fn clock(w: &SequenceWindow, this: &Entity<SequenceWindow>, cx: &App) -> impl IntoElement {
    let main = w.main.read(cx);
    let running = main.sim.running;
    let time = main.sim.time_s();
    let speed = main.sim.speed;
    let set = this.clone();
    let speeds = Speed::ALL
        .iter()
        .fold(ToggleGroup::new("velocidad-editor"), |g, s| {
            g.item(ToggleItem::new(s.label()).label(s.label()))
        })
        .selected([speed.label()])
        .on_change(move |values, _, cx| {
            let Some(s) = values
                .first()
                .and_then(|v| Speed::ALL.into_iter().find(|s| s.label() == v.as_ref()))
            else {
                return;
            };
            set.update(cx, |w, cx| {
                w.main.update(cx, |m, cx| {
                    m.set_speed(s);
                    cx.notify();
                })
            })
        });
    let (icon, tip) = if running {
        (IconName::Pause, "Pausar la simulación")
    } else {
        (IconName::Play, "Correr la simulación")
    };
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            IconButton::new("reloj-correr", icon)
                .variant(ButtonVariant::Primary)
                .tooltip(tip)
                .on_click(on(this, |w, cx| {
                    w.main.update(cx, |m, cx| {
                        m.toggle_running();
                        cx.notify();
                    })
                })),
        )
        .child(
            IconButton::new("reloj-paso", IconName::StepForward)
                .tooltip("Un paso de simulación (1 s)")
                .disabled(running)
                .on_click(on(this, |w, cx| {
                    w.main.update(cx, |m, cx| {
                        m.step_once();
                        cx.notify();
                    })
                })),
        )
        .child(speeds)
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().colors.fg_muted)
                .child(hms(time)),
        )
}
