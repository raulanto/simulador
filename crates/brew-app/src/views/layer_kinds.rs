//! Capas por tipo, arriba del panel de Capas: un interruptor por cada clase de cosa del plano
//! (equipos, tuberías, designaciones, instrumentos, sensores en tubería, lecturas, señales,
//! anotaciones, áreas, hoja y guías), «Solo» para ver únicamente esa capa y el candado que la
//! deja a la vista sin dejar elegirla ni moverla.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;

type Flag = fn(&mut PlantWindow) -> &mut bool;

type Get = fn(&PlantWindow) -> bool;

/// Filas de `KINDS` que se pueden bloquear (su bit en `PidState::locked`).
pub const L_EQUIPMENT: usize = 0;
pub const L_PIPES: usize = 1;
pub const L_INSTRUMENTS: usize = 3;
pub const L_NOTES: usize = 7;
pub const L_AREAS: usize = 8;
pub const L_GUIDES: usize = 10;
const LOCKABLE: [usize; 6] = [
    L_EQUIPMENT,
    L_PIPES,
    L_INSTRUMENTS,
    L_NOTES,
    L_AREAS,
    L_GUIDES,
];

const KINDS: [(&str, Get, Flag); 12] = [
    (
        "Equipos",
        |w| w.pid.show_equipment,
        |w| &mut w.pid.show_equipment,
    ),
    ("Tuberías", |w| w.pid.show_pipes, |w| &mut w.pid.show_pipes),
    (
        "Designaciones de línea",
        |w| w.show_pipe_labels,
        |w| &mut w.show_pipe_labels,
    ),
    (
        "Instrumentos (burbujas)",
        |w| w.show_instruments,
        |w| &mut w.show_instruments,
    ),
    (
        "Sensores en tubería",
        |w| w.pid.show_pipe_sensors,
        |w| &mut w.pid.show_pipe_sensors,
    ),
    (
        "Lecturas en vivo",
        |w| w.pid.show_readings,
        |w| &mut w.pid.show_readings,
    ),
    (
        "Señales",
        |w| w.pid.show_signals,
        |w| &mut w.pid.show_signals,
    ),
    (
        "Anotaciones",
        |w| w.pid.show_notes,
        |w| &mut w.pid.show_notes,
    ),
    ("Áreas", |w| w.pid.show_areas, |w| &mut w.pid.show_areas),
    (
        "Hoja y rótulo",
        |w| w.pid.show_sheet,
        |w| &mut w.pid.show_sheet,
    ),
    ("Guías", |w| w.pid.show_guides, |w| &mut w.pid.show_guides),
    (
        "Rutas de transporte",
        |w| w.pid.show_routes,
        |w| &mut w.pid.show_routes,
    ),
];

pub fn layer_kinds(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    div()
        .flex()
        .flex_col()
        .gap_1()
        .pb_2()
        .border_b_1()
        .border_color(colors.border)
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Capas por tipo"),
        )
        .children(KINDS.iter().enumerate().map(|(i, (name, get, flag))| {
            let (flag, on) = (*flag, get(w));
            let (t1, t2, t3) = (this.clone(), this.clone(), this.clone());
            let locked = w.pid.locked(i);
            let lock = LOCKABLE.contains(&i).then(|| {
                IconButton::new(
                    ("capa-bloqueo", i),
                    if locked {
                        IconName::Lock
                    } else {
                        IconName::LockOpen
                    },
                )
                .variant(ButtonVariant::Ghost)
                .tooltip(format!(
                    "{} «{name}»",
                    if locked {
                        "Desbloquear"
                    } else {
                        "Bloquear (se ve pero no se elige)"
                    }
                ))
                .on_click(move |_, _, cx| {
                    t3.update(cx, |w, cx| {
                        w.pid.locked ^= 1 << i;
                        cx.notify();
                    })
                })
            });
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_sm()
                .child(
                    IconButton::new(
                        ("capa-tipo", i),
                        if on { IconName::Eye } else { IconName::EyeOff },
                    )
                    .variant(ButtonVariant::Ghost)
                    .tooltip(format!(
                        "{} «{name}»",
                        if on { "Ocultar" } else { "Mostrar" }
                    ))
                    .on_click(move |_, _, cx| {
                        t1.update(cx, |w, cx| {
                            let v = flag(w);
                            *v = !*v;
                            cx.notify();
                        })
                    }),
                )
                .child(
                    div()
                        .flex_1()
                        .text_color(if on { colors.fg } else { colors.fg_muted })
                        .child(*name),
                )
                .children(lock)
                .child(
                    IconButton::new(("capa-solo", i), IconName::Crosshair)
                        .variant(ButtonVariant::Ghost)
                        .tooltip(format!("Solo «{name}»: oculta las demás capas"))
                        .on_click(move |_, _, cx| {
                            t2.update(cx, |w, cx| {
                                for (k, (_, _, f)) in KINDS.iter().enumerate() {
                                    *f(w) = k == i;
                                }
                                cx.notify();
                            })
                        }),
                )
        }))
}
