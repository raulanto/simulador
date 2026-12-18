//! Diagrama de la secuencia: el `InfiniteCanvas` de Ely dibuja las flechas (y figuras simples
//! debajo); encima, una capa propia pinta las formas ISO o Arena de cada nodo y las entidades,
//! y deja elegir, arrastrar y conectar desde los puertos «Sí» y «No».

use brew_core::{Plant, Sequence};
use ely_gpui_component::{canvas::InfiniteCanvas, theme::ActiveTheme};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent, ParentElement,
    PathBuilder, Styled, canvas, div, point, px,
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
    let colors = &cx.theme().colors;
    let color = colors.accent;
    let still = cx.theme().reduced_motion;
    let figures = figures(w, plant, seq, nodes, cx);
    let (dots, travelling) = super::entities::dots(w, plant, seq, nodes, still);
    let zoom = w.viewport.zoom;
    let (busy, queued, edge) = (colors.accent, colors.fg_muted, colors.bg);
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
                    for (fig, ink, width) in &figures {
                        super::shapes::paint(fig, bounds, edge, *ink, *width, window);
                    }
                    super::entities::paint(&dots, zoom, bounds, busy, queued, edge, window);
                    if travelling {
                        window.request_animation_frame();
                    }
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
                .map(|n| super::card::node(w, plant, seq, n, locked, this.clone(), cx)),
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

/// Puerto de salida: abajo «Sí» (siguiente), a la derecha «No» (si falla o no se cumple).
pub(super) fn port(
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

/// Forma de cada nodo en px de la capa, con el tono de su clase o el color de su estado.
fn figures(
    w: &SequenceWindow,
    plant: &Plant,
    seq: &Sequence,
    nodes: &[Node],
    cx: &App,
) -> Vec<(super::shapes::Figure, gpui::Hsla, f32)> {
    let colors = &cx.theme().colors;
    let view = w.viewport;
    nodes
        .iter()
        .map(|n| {
            let (x, y) = view.to_view((n.frame.x, n.frame.y));
            let kind = n.step.map(|i| seq.steps[i].kind);
            let fig =
                super::shapes::figure(kind, x, y, n.frame.w * view.zoom, n.frame.h * view.zoom);
            let hue = colors.hue(super::shapes::hue(kind), "nodo");
            let chosen = n.step.is_some() && w.node.as_ref().is_some_and(|id| id.0 == n.key);
            let s = n
                .step
                .map(|i| super::card::state(plant, seq, i))
                .unwrap_or_default();
            let (ink, width) = if s.failed {
                (colors.danger, 3.0)
            } else if s.active || chosen {
                (colors.accent, 3.0)
            } else if s.done {
                (colors.success, 2.5)
            } else {
                (hue, 1.5)
            };
            (fig, ink, width)
        })
        .collect()
}
