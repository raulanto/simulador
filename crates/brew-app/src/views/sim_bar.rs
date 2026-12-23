//! Grupo de la simulación en la barra superior: correr, velocidad, reiniciar y reloj.

use brew_core::{Mode, Plant};
use brew_sim::Speed;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton, ToggleGroup, ToggleItem},
    data_display::{Badge, Tone},
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
};
use gpui::{AnyElement, Entity, IntoElement, ParentElement, Styled, div};

use super::act;
use crate::app::PlantWindow;
use crate::app::session::clock;

/// `compact`: la velocidad en un menú y la semilla en el tooltip de reiniciar.
pub fn sim_controls(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    compact: bool,
) -> impl IntoElement {
    let real = plant.project.mode == Mode::Real;
    let (icon, tip) = if w.sim.running {
        (IconName::Pause, "Pausar la simulación")
    } else {
        (IconName::Play, "Iniciar la simulación")
    };
    let (label, state, tone) = run_state(w.sim.running, w.sim.time_s());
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
    let menu = Speed::ALL.iter().fold(Menu::new(), |m, s| {
        let (this, speed) = (this.clone(), *s);
        m.item(
            MenuItem::new(format!("{} · {} s por segundo", s.label(), s.factor())).on_click(
                move |_, cx| {
                    this.update(cx, |w, cx| {
                        w.set_speed(speed);
                        cx.notify();
                    })
                },
            ),
        )
    });
    let speed: AnyElement = if compact {
        DropdownMenu::new("velocidad-menu", w.sim.speed.label(), menu)
            .variant(ButtonVariant::Outline)
            .into_any_element()
    } else {
        speeds.into_any_element()
    };
    let clock_text = if compact {
        clock(w.sim.time_s())
    } else {
        format!("{} · semilla {}", clock(w.sim.time_s()), w.sim.seed)
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .child(if compact {
            IconButton::new("correr", icon)
                .variant(ButtonVariant::Primary)
                .tooltip(format!("{tip} · {state}"))
                .disabled(real)
                .on_click(act(&this, |w| w.toggle_running()))
                .into_any_element()
        } else {
            Button::new("correr", label)
                .icon(icon)
                .variant(ButtonVariant::Primary)
                .disabled(real)
                .on_click(act(&this, |w| w.toggle_running()))
                .into_any_element()
        })
        .children((!compact).then(|| Badge::new(state).tone(tone).dot()))
        .child(speed)
        .child(
            IconButton::new("reiniciar", IconName::RotateCcw)
                .tooltip(format!(
                    "Reiniciar: ollas vacías, todo apagado y etapa E0 (semilla {})",
                    w.sim.seed
                ))
                .on_click(act(&this, |w| w.reset_simulation())),
        )
        .child(div().px_1().text_sm().whitespace_nowrap().child(clock_text))
        .children(
            plant
                .emergency()
                .then(|| Badge::new("Paro activo").tone(Tone::Danger).dot()),
        )
}

/// Texto del botón, estado y tono: detenida (en cero), corriendo o en pausa.
fn run_state(running: bool, time_s: f64) -> (&'static str, &'static str, Tone) {
    match (running, time_s > 0.0) {
        (true, _) => ("Pausar", "Corriendo", Tone::Success),
        (false, true) => ("Continuar", "En pausa", Tone::Warning),
        (false, false) => ("Iniciar simulación", "Detenida", Tone::Neutral),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn el_boton_dice_el_estado() {
        assert_eq!(super::run_state(false, 0.0).1, "Detenida");
        assert_eq!(super::run_state(true, 5.0).0, "Pausar");
        assert_eq!(super::run_state(false, 5.0).1, "En pausa");
    }
}
