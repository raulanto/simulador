//! Lo que va dentro y alrededor de cada nodo: su icono y texto (escalados con el zoom y dentro
//! de la forma), el estado en vivo, los contadores estilo Arena y los avisos. La forma la pinta
//! la capa del diagrama (`shapes.rs`); aquí está la parte que se elige, arrastra y conecta.

use brew_core::{Plant, Sequence, StepKind};
use ely_gpui_component::{
    data_display::{Badge, Tone},
    primitives::Icon,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    div, prelude::FluentBuilder, px,
};

use super::layout::{self, Node};
use crate::app::sequence_window::{Branch, SequenceWindow};
use crate::scale::xy;

/// Cómo está el nodo `i` en la corrida.
#[derive(Clone, Copy, Default)]
pub struct State {
    pub active: bool,
    pub failed: bool,
    pub done: bool,
}

pub fn state(plant: &Plant, seq: &Sequence, i: usize) -> State {
    let Some(r) = plant.run() else {
        return State::default();
    };
    let here = r.sequence_id == seq.id;
    let live = !r.status.is_over();
    State {
        active: live && ((here && r.step == i) || r.calling(&seq.id) == Some(i)),
        failed: here && r.failed == Some(i),
        done: here && r.done.contains(&i),
    }
}

/// Margen horizontal para que el texto quede dentro de la forma (el rombo es más angosto).
fn inset(kind: Option<StepKind>) -> f32 {
    use StepKind::*;
    match kind {
        Some(Decision | Decide | Authorization) => 0.2,
        Some(Data | Predefined | Preparation | Create | Dispose) => 0.12,
        Some(Connector) => 0.08,
        _ => 0.06,
    }
}

pub fn node(
    w: &SequenceWindow,
    plant: &Plant,
    seq: &Sequence,
    n: &Node,
    locked: bool,
    this: Entity<SequenceWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let view = w.viewport;
    let zoom = view.zoom;
    let (x, y) = view.to_view((n.frame.x, n.frame.y));
    let (bw, bh) = (n.frame.w * zoom, n.frame.h * zoom);
    let kind = n.step.map(|i| seq.steps[i].kind);
    let font = (12.5 * zoom).clamp(4.5, 22.0);
    let text = |t: String, icon: Option<ely_gpui_component::primitives::IconName>| {
        div()
            .absolute()
            .inset_0()
            .px(px(bw * inset(kind)))
            .flex()
            .items_center()
            .justify_center()
            .gap_1()
            .text_size(px(font))
            .line_height(px(font * 1.2))
            .text_center()
            .overflow_hidden()
            .children(icon.filter(|_| zoom > 0.45).map(|i| {
                use ely_gpui_component::theme::IconSize;
                let size = if font < 10.0 {
                    IconSize::Xs
                } else if font < 13.0 {
                    IconSize::Sm
                } else if font < 17.0 {
                    IconSize::Md
                } else {
                    IconSize::Lg
                };
                Icon::new(i).size(size)
            }))
            .child(div().min_w_0().child(t))
    };
    let body = div().absolute().left(px(x)).top(px(y)).w(px(bw)).h(px(bh));
    let Some(i) = n.step else {
        // «Fin» recibe cables: soltar ahí termina la rama.
        let drop = this.clone();
        let label = if n.key == layout::START {
            "Inicio"
        } else {
            "Fin"
        };
        return body
            .child(text(label.into(), None))
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                cx.stop_propagation();
                drop.update(cx, |w, cx| {
                    w.release(None, cx);
                    cx.notify();
                })
            })
            .into_any_element();
    };
    let step = &seq.steps[i];
    let id = step.id.clone();
    let s = state(plant, seq, i);
    let issues = seq.step_issues(i, &plant.project);
    let run = plant.run().filter(|r| r.sequence_id == seq.id);
    let (press, drop) = (this.clone(), this.clone());
    let mut badges = Vec::new();
    if s.active {
        let status = plant.run().map_or("", |r| r.status.label());
        badges.push(Badge::new(status).tone(Tone::Info).dot());
    } else if s.failed {
        badges.push(Badge::new("Falló").tone(Tone::Danger).dot());
    } else if s.done {
        badges.push(Badge::new("Hecho").tone(Tone::Success).dot());
    }
    if !issues.is_empty() {
        badges.push(Badge::new(format!("⚠ {}", issues.len())).tone(Tone::Warning));
    }
    let here = run.is_some_and(|r| r.step == i);
    let live = (s.active && here)
        .then(|| live_text(plant, seq, i))
        .flatten();
    let counters = run.and_then(|r| counters(r, step.kind, i));
    let below = layout::on_fail_text(seq, i)
        .into_iter()
        .chain(live)
        .chain(counters)
        .chain(issues.first().cloned());
    let label = if step.kind == StepKind::Connector {
        String::new()
    } else {
        step.label.clone()
    };
    body.id(format!("nodo-{}", id))
        .when(!locked, |b| b.cursor_grab())
        .child(text(label, Some(super::shapes::icon(step.kind))))
        .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
            cx.stop_propagation();
            press.update(cx, |w, cx| {
                window.focus(&w.focus, cx);
                // En marcha solo se elige, para ver el nodo; no se mueve.
                if locked {
                    w.node = Some(id.clone());
                } else {
                    w.press_node(id.clone(), xy(ev.position));
                }
                cx.notify();
            })
        })
        .on_mouse_up(MouseButton::Left, {
            let id = step.id.clone();
            move |_, _, cx| {
                cx.stop_propagation();
                drop.update(cx, |w, cx| {
                    w.release(Some(id.clone()), cx);
                    cx.notify();
                })
            }
        })
        .child(
            div()
                .absolute()
                .right_0()
                .top(px(-22.0))
                .flex()
                .gap_1()
                .children(badges),
        )
        .child(
            div()
                .absolute()
                // A la izquierda del nodo: abajo pasa la flecha y a la derecha sale «No».
                .right(px(bw + 10.0))
                .top_0()
                .flex()
                .flex_col()
                .items_end()
                .text_xs()
                .whitespace_nowrap()
                .text_color(colors.fg_muted)
                .children(below.map(|t| div().child(t))),
        )
        .when(!locked, |b| {
            b.child(super::diagram::port(
                step.id.clone(),
                Branch::Yes,
                bw,
                bh,
                this.clone(),
                cx,
            ))
            .child(super::diagram::port(
                step.id.clone(),
                Branch::No,
                bw,
                bh,
                this,
                cx,
            ))
        })
        .into_any_element()
}

/// Contadores estilo Arena del nodo: en proceso, en cola, utilización y registros.
fn counters(r: &brew_core::SequenceRun, kind: StepKind, i: usize) -> Option<String> {
    let stats = r.stats.get(i).copied().unwrap_or_default();
    let (busy, queue) = r.at(i);
    let mut parts = Vec::new();
    if stats.entered > 0 && (kind.is_arena() || !r.others.is_empty()) {
        parts.push(format!("entraron {}", stats.entered));
    }
    if kind == StepKind::Module {
        let used = if r.time_s > 0.0 {
            stats.busy_s / r.time_s * 100.0
        } else {
            0.0
        };
        parts.push(format!(
            "en proceso {busy} · cola {queue} · uso {used:.0} %"
        ));
    } else if queue > 1 {
        parts.push(format!("esperando {queue}"));
    }
    if kind == StepKind::Record && stats.record > 0.0 {
        parts.push(format!("registros {:.0}", stats.record));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Tiempo del paso contra su máximo y el valor actual de los sensores que espera.
fn live_text(plant: &Plant, seq: &Sequence, i: usize) -> Option<String> {
    let run = plant.run()?;
    let step = seq.steps.get(i)?;
    let time = if step.timeout_s > 0.0 {
        format!("{:.0} / {:.0} s", run.step_elapsed_s, step.timeout_s)
    } else {
        format!("{:.0} s", run.step_elapsed_s)
    };
    let values = step
        .advance
        .iter()
        .filter_map(|c| c.sensor())
        .filter_map(|id| plant.project.sensor(id))
        .map(|s| crate::views::readout::reading(plant, s));
    Some(
        std::iter::once(time)
            .chain(values)
            .collect::<Vec<_>>()
            .join(" · "),
    )
}
