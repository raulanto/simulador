//! Capas por tipo, arriba del panel de Capas: un interruptor por cada clase de cosa del plano
//! (equipos, tuberías, designaciones, instrumentos, sensores en tubería, lecturas, señales,
//! anotaciones, áreas, hoja y guías) y «Solo» para ver únicamente esa capa.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;

type Flag = fn(&mut PlantWindow) -> &mut bool;

type Get = fn(&PlantWindow) -> bool;

const KINDS: [(&str, Get, Flag); 11] = [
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
            let (t1, t2) = (this.clone(), this.clone());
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
