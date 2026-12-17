//! Controles de la simulación, modo de operación y paro de emergencia.

use brew_core::{Command, Mode, Plant};
use brew_sim::Speed;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::act;
use crate::app::PlantWindow;
use crate::app::session::{SEED, clock};

pub fn sim_bar(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let real = plant.project.mode == Mode::Real;
    let speeds = Speed::ALL.map(|speed| {
        let variant = if w.sim.speed == speed {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        };
        Button::new(speed.label(), speed.label())
            .variant(variant)
            .on_click(act(&this, move |w| w.set_speed(speed)))
    });
    let (mode_to, mode_label) = match plant.project.mode {
        Mode::Test => (Mode::Real, "Pasar a modo real"),
        Mode::Real => (Mode::Test, "Volver a modo prueba"),
    };
    let estop = if plant.emergency() {
        Button::new("paro", "Restablecer paro")
            .variant(ButtonVariant::Outline)
            .on_click(act(&this, |w| w.run(Command::ResetEmergency)))
    } else {
        Button::new("paro", "PARO DE EMERGENCIA")
            .variant(ButtonVariant::Danger)
            .on_click(act(&this, |w| w.run(Command::EmergencyStop)))
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .border_t_1()
        .border_color(cx.theme().colors.border)
        .child(
            Button::new("correr", if w.sim.running { "Pausar" } else { "Iniciar" })
                .variant(ButtonVariant::Primary)
                .disabled(real)
                .on_click(act(&this, |w| w.toggle_running())),
        )
        .children(speeds)
        .child(
            Button::new("reiniciar", "Reiniciar")
                .variant(ButtonVariant::Secondary)
                .on_click(act(&this, |w| w.reset_simulation())),
        )
        .child(
            div()
                .text_sm()
                .child(format!("t = {} · semilla {SEED}", clock(w.sim.time_s()))),
        )
        .children(
            real.then(|| Badge::new("Modo real: sin hardware, no se opera").tone(Tone::Warning)),
        )
        .children(plant.emergency().then(|| {
            Badge::new("Paro de emergencia activo")
                .tone(Tone::Danger)
                .dot()
        }))
        .child(div().flex_1())
        .child(
            Button::new("modo", mode_label)
                .variant(ButtonVariant::Ghost)
                .on_click(act(&this, move |w| {
                    w.run(Command::SetMode { mode: mode_to })
                })),
        )
        .child(estop)
}
