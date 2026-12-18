//! Diagrama de la secuencia: el `InfiniteCanvas` de Ely dibuja los nodos con las figuras de
//! `FlowChart` (`Step`) y las flechas; encima, una capa propia para elegir, arrastrar, conectar
//! desde los puertos «Sí» y «No», marcar el estado en vivo y los avisos de cada nodo.

use brew_core::{Plant, Sequence};
use ely_gpui_component::{
    canvas::InfiniteCanvas,
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent,
    ParentElement, PathBuilder, Styled, canvas, div, point, prelude::FluentBuilder, px,
};

use super::layout::{self, Node};
use crate::app::sequence_window::{Branch, FlowGesture, SequenceWindow};
use crate::scale::xy;

const DOT: f32 = 12.0;

pub fn diagram(
    w: &SequenceWindow,
    plant: &Plant,
    seq: &Sequence,
    this: Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let nodes = layout::nodes_with(seq, |id| w.drag_offset(id));
    let locked = SequenceWindow::locked(plant, seq);
    let on_view = this.clone();
    let chart = InfiniteCanvas::new("flujo", w.viewport)
        .shapes(nodes.iter().map(|n| layout::shape(seq, n)))
        .links(layout::links(seq))
        .on_viewport(move |v, _, cx| {
            on_view.update(cx, |w, cx| {
                w.viewport = v;
                cx.notify();
            })
        })
        .layer(overlay(w, plant, seq, &nodes, locked, this.clone(), cx));
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(chart)
        .children(super::floating::floating(w, &nodes, locked, this, cx))
}

fn overlay(
    w: &SequenceWindow,
    plant: &Plant,
    seq: &Sequence,
    nodes: &[Node],
    locked: bool,
    this: Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let (size, origin) = (w.canvas_size.clone(), w.canvas_origin.clone());
    let wire = wire(w, nodes);
    let color = cx.theme().colors.accent;
    let (moving, up, out) = (this.clone(), this.clone(), this.clone());
    let end = |this: Entity<SequenceWindow>| {
        move |_: &gpui::MouseUpEvent, _: &mut gpui::Window, cx: &mut App| {
            this.update(cx, |w, cx| {
                w.release(None, cx);
                cx.notify();
            })
        }
    };
    div()
        .absolute()
        .inset_0()
        .on_mouse_move(move |ev: &MouseMoveEvent, _, cx| {
            if ev.pressed_button == Some(MouseButton::Left) {
                moving.update(cx, |w, cx| {
                    if w.drag_to(xy(ev.position)) {
                        cx.notify();
                    }
                });
            }
        })
        .on_mouse_up(MouseButton::Left, end(up))
        .on_mouse_up_out(MouseButton::Left, end(out))
        .child(
            canvas(
                move |bounds, window, _| {
                    let measured = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    origin.set((f32::from(bounds.origin.x), f32::from(bounds.origin.y)));
                    if size.get() != measured {
                        size.set(measured);
                        window.refresh();
                    }
                },
                move |bounds, _, window, _| {
                    // Cable que se arrastra desde un puerto hasta el puntero.
                    let Some((from, to)) = wire else { return };
                    let at = |(x, y): (f32, f32)| {
                        point(bounds.origin.x + px(x), bounds.origin.y + px(y))
                    };
                    let mut path = PathBuilder::stroke(px(2.0)).dash_array(&[px(6.0), px(4.0)]);
                    path.move_to(at(from));
                    path.line_to(point(px(to.0), px(to.1)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                },
            )
            .absolute()
            .size_full(),
        )
        .children(
            nodes
                .iter()
                .map(|n| node(w, plant, seq, n, locked, this.clone(), cx)),
        )
}

/// Del puerto (en px de la capa) al puntero (en px de ventana), si se está conectando.
fn wire(w: &SequenceWindow, nodes: &[Node]) -> Option<((f32, f32), (f32, f32))> {
    let FlowGesture::Wiring { from, branch, now } = &w.gesture else {
        return None;
    };
    let n = nodes.iter().find(|n| n.key == from.0)?;
    let (x, y) = w.viewport.to_view((n.frame.x, n.frame.y));
    let (bw, bh) = (n.frame.w * w.viewport.zoom, n.frame.h * w.viewport.zoom);
    let port = match branch {
        Branch::Yes => (x + bw / 2.0, y + bh),
        Branch::No => (x + bw, y + bh / 2.0),
    };
    Some((port, *now))
}

fn node(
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
    let (x, y) = view.to_view((n.frame.x, n.frame.y));
    let (bw, bh) = (n.frame.w * view.zoom, n.frame.h * view.zoom);
    let body = div().absolute().left(px(x)).top(px(y)).w(px(bw)).h(px(bh));
    let Some(i) = n.step else {
        // «Fin» recibe cables: soltar ahí termina la rama.
        let drop = this.clone();
        return body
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
    let run = plant.run().filter(|r| r.sequence_id == seq.id);
    let active = run.is_some_and(|r| !r.status.is_over() && r.step == i);
    let failed = run.is_some_and(|r| r.failed == Some(i));
    let done = run.is_some_and(|r| r.done.contains(&i));
    let chosen = w.node.as_ref() == Some(&id);
    let issues = seq.step_issues(i, &plant.project);
    let border = if failed {
        colors.danger
    } else if active || chosen {
        colors.accent
    } else if done {
        colors.success
    } else {
        gpui::transparent_black()
    };
    let (press, drop) = (this.clone(), this.clone());
    let mut badges = Vec::new();
    if active {
        badges.push(
            Badge::new(run.map_or(String::new(), |r| r.status.label().to_string()))
                .tone(Tone::Info)
                .dot(),
        );
    } else if failed {
        badges.push(Badge::new("Falló").tone(Tone::Danger).dot());
    } else if done {
        badges.push(Badge::new("Hecho").tone(Tone::Success).dot());
    }
    if !issues.is_empty() {
        badges.push(Badge::new(format!("⚠ {}", issues.len())).tone(Tone::Warning));
    }
    let live = active.then(|| live_text(plant, seq, i)).flatten();
    let below = layout::on_fail_text(seq, i)
        .into_iter()
        .chain(live)
        .chain(issues.first().cloned());
    body.id(format!("nodo-{}", id))
        .rounded_md()
        .border_2()
        .border_color(border)
        .when(!locked, |b| b.cursor_grab())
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
            b.child(port(step.id.clone(), Branch::Yes, bw, bh, this.clone(), cx))
                .child(port(step.id.clone(), Branch::No, bw, bh, this, cx))
        })
        .into_any_element()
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

/// Puerto de salida: abajo «Sí» (siguiente), a la derecha «No» (si falla o no se cumple).
fn port(
    id: brew_core::ElementId,
    branch: Branch,
    bw: f32,
    bh: f32,
    this: Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let (left, top, tone) = match branch {
        Branch::Yes => (bw / 2.0 - DOT / 2.0, bh - DOT / 2.0, colors.success),
        Branch::No => (bw - DOT / 2.0, bh / 2.0 - DOT / 2.0, colors.danger),
    };
    div()
        .id(format!("puerto-{id}-{branch:?}"))
        .absolute()
        .left(px(left))
        .top(px(top))
        .size(px(DOT))
        .rounded_full()
        .border_2()
        .border_color(colors.bg)
        .bg(tone)
        .cursor_crosshair()
        .on_mouse_down(MouseButton::Left, move |ev, _, cx| {
            cx.stop_propagation();
            this.update(cx, |w, cx| {
                w.press_port(id.clone(), branch, xy(ev.position));
                cx.notify();
            })
        })
}
