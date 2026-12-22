//! Barra de la pestaña Historial: grabar o pausar, tipo, días o rango de fechas, escenario y
//! acercamiento de la tendencia por corrida.

use brew_db::history::{RunKind, RunRow};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    data_display::{Badge, Tone},
    forms::{DateRangePicker, Switch},
    primitives::IconName,
};
use gpui::{Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::act_cx;

pub(super) fn segmented(
    id: &'static str,
    selected: &'static str,
    options: &[(&'static str, &'static str)],
    this: &Entity<PlantWindow>,
    set: fn(&mut PlantWindow, &str),
) -> SegmentedControl {
    let this = this.clone();
    options
        .iter()
        .fold(SegmentedControl::new(id, selected), |s, (v, l)| {
            s.segment(*v, *l, None)
        })
        .on_change(move |v, _, cx| {
            let v = v.to_string();
            this.update(cx, |w, cx| {
                set(w, &v);
                w.history_reload();
                cx.notify();
            });
        })
}

/// «Grabar historial» y si hay una corrida grabándose.
pub(super) fn recording(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    let enabled = w
        .plant
        .as_ref()
        .is_ok_and(|p| p.project.settings.history.record);
    let on = enabled && !w.history.paused;
    let this2 = this.clone();
    let state = match (enabled, on, w.history.recording()) {
        (false, ..) => Badge::new("Apagado en Configuración").tone(Tone::Neutral),
        (_, false, _) => Badge::new("En pausa").tone(Tone::Warning),
        (_, true, Some(_)) => Badge::new("Grabando").tone(Tone::Success).dot(),
        (_, true, None) => Badge::new("Listo: graba al correr la simulación").tone(Tone::Info),
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .child(
            Switch::new("hist-grabar", on)
                .label("Grabar historial")
                .disabled(!enabled)
                .on_change(move |v, _, cx| {
                    this2.update(cx, |w, cx| {
                        w.history_set_recording(v);
                        w.history_reload();
                        cx.notify();
                    });
                }),
        )
        .child(state)
        .child(div().flex_1())
        .child(
            Button::new("hist-actualizar", "Actualizar")
                .icon(IconName::History)
                .variant(ButtonVariant::Ghost)
                .on_click(act_cx(this, |w, _| w.history_reload())),
        )
}

fn scenarios(runs: &[RunRow]) -> Vec<String> {
    let mut out: Vec<String> = runs.iter().map(|r| r.info.scenario.clone()).collect();
    out.sort();
    out.dedup();
    out
}

pub(super) fn filters(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    let ui = &w.history_ui;
    let kind = match ui.kind {
        None => "todas",
        Some(RunKind::Interactive) => "interactivas",
        Some(RunKind::Experiment) => "experimentos",
    };
    let days = match (ui.range, ui.days) {
        (Some(_), _) => "rango",
        (None, 1) => "1",
        (None, 7) => "7",
        (None, 30) => "30",
        _ => "0",
    };
    let range = {
        let this = this.clone();
        DateRangePicker::new("hist-rango", ui.range)
            .placeholder("Desde … hasta")
            .on_change(move |span, _, cx| {
                this.update(cx, |w, cx| {
                    w.history_ui.range = Some(span);
                    w.history_reload();
                    cx.notify();
                });
            })
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(segmented(
            "hist-tipo",
            kind,
            &[
                ("todas", "Todas"),
                ("interactivas", "Interactivas"),
                ("experimentos", "Experimentos"),
            ],
            this,
            |w, v| {
                w.history_ui.kind = match v {
                    "interactivas" => Some(RunKind::Interactive),
                    "experimentos" => Some(RunKind::Experiment),
                    _ => None,
                }
            },
        ))
        .child(segmented(
            "hist-dias",
            days,
            &[
                ("0", "Todo"),
                ("1", "Últimas 24 h"),
                ("7", "7 días"),
                ("30", "30 días"),
            ],
            this,
            |w, v| {
                w.history_ui.range = None;
                w.history_ui.days = v.parse().unwrap_or(0);
            },
        ))
        .child(range)
        .child(crate::views::rules::menu(
            "hist-escenario",
            ui.scenario
                .clone()
                .unwrap_or_else(|| "Todos los escenarios".into()),
            std::iter::once((None, "Todos los escenarios".to_string())).chain(
                scenarios(&ui.runs)
                    .into_iter()
                    .map(|s| (Some(s.clone()), s)),
            ),
            true,
            this,
            |w, s, _| {
                w.history_ui.scenario = s;
                w.history_reload();
            },
        ))
}

/// Acercamiento de la tendencia por corrida.
pub(super) fn zoom(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    segmented(
        "hist-zoom",
        ["todo", "hora", "10min"][usize::from(w.history_ui.zoom.min(2))],
        &[
            ("todo", "Toda la corrida"),
            ("hora", "Primera hora"),
            ("10min", "Primeros 10 min"),
        ],
        this,
        |w, v| {
            w.history_ui.zoom = match v {
                "hora" => 1,
                "10min" => 2,
                _ => 0,
            }
        },
    )
}
