//! Capa de interacción sobre el plano, en píxeles de vista: cuerpo de cada equipo
//! (arrastrar, seleccionar, medir), su etiqueta de tamaño fijo y sus puertos.

use brew_core::style::orient::{self, Side};
use brew_core::{Equipment, Plant, PortDirection, PortRef};
use ely_gpui_component::{
    canvas::{Frame, Guide, SnapIndicator, TransformHandles},
    data_display::Badge,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent, ParentElement,
    Styled, canvas, div, prelude::FluentBuilder, px,
};

use super::{figure, pipes};
use crate::app::{Gesture, PlantWindow, Tool};
use crate::scale::{self, xy};
use crate::theme::state_tone;

const DOT: f32 = 10.0;
/// Lado del asa para cambiar el tamaño, en px.
const GRIP: f32 = 10.0;

pub fn overlay(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let size = w.canvas_size.clone();
    let origin = w.pid.origin.clone();
    let drawn = pipes::styled(w, plant, cx);
    let (paper, paper_text) = super::sheet_frame::sheet(w, plant, cx);
    let mut marks = paper;
    marks.extend(super::pid_draw::strokes(w, plant, cx));
    marks.extend(super::routes::strokes(w, plant, cx));
    marks.extend(pipes::draft(w, plant, cx));
    let (moving, up, out, down) = (this.clone(), this.clone(), this.clone(), this.clone());
    let focus = w.focus.clone();
    let end = |this: Entity<PlantWindow>| {
        move |ev: &gpui::MouseUpEvent, _: &mut gpui::Window, cx: &mut App| {
            this.update(cx, |w, cx| {
                if w.ruler_release(xy(ev.position)) {
                } else if w.pid.guide_drag.is_some() {
                    w.end_guide_drag();
                } else {
                    w.drag_end();
                }
                cx.notify();
            })
        }
    };
    div()
        .absolute()
        .inset_0()
        // Cualquier clic en el plano le devuelve el foco a la ventana, así R, F, las flechas y Supr
        // sirven aunque antes se escribiera en un campo. Un campo del lienzo lo vuelve a tomar.
        .capture_any_mouse_down(move |_, window, cx| window.focus(&focus, cx))
        .on_mouse_move(move |ev: &MouseMoveEvent, _, cx| {
            if ev.pressed_button == Some(MouseButton::Left) {
                moving.update(cx, |w, cx| {
                    if w.drag_guide(xy(ev.position)) || w.drag_to(xy(ev.position)) {
                        cx.notify();
                    }
                });
            } else {
                moving.update(cx, |w, cx| {
                    if w.wiring_points().is_some() {
                        w.pid_hover(xy(ev.position));
                        cx.notify();
                    }
                });
            }
        })
        .on_mouse_up(MouseButton::Left, end(up))
        // Trazando una tubería: un clic en el plano pone un quiebre.
        .when(w.wiring_points().is_some(), |d| {
            d.on_mouse_down(MouseButton::Left, move |ev, _, cx| {
                cx.stop_propagation();
                down.update(cx, |w, cx| {
                    w.wiring_click(xy(ev.position));
                    cx.notify();
                })
            })
        })
        .on_mouse_up_out(MouseButton::Left, end(out))
        .child(
            canvas(
                move |bounds, window, _| {
                    origin.set((f32::from(bounds.origin.x), f32::from(bounds.origin.y)));
                    let measured = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    if size.get() != measured {
                        size.set(measured);
                        window.refresh();
                    }
                },
                move |bounds, _, window, _| {
                    super::stroke::paint(&marks, bounds, window);
                    pipes::paint(&drawn, bounds, window);
                },
            )
            .absolute()
            .size_full(),
        )
        .children(paper_text)
        .children(super::pid_draw::labels(w, plant, this.clone(), cx))
        .children(super::routes::labels(w, plant, cx))
        .children(
            plant
                .project
                .equipment
                .iter()
                .filter(|e| w.shows(plant, e))
                .map(|e| equipment(w, plant, e, this.clone(), cx)),
        )
        .children(if w.show_pipe_labels && w.pid.show_pipes {
            super::pipe_marks::labels(w, plant, cx)
        } else {
            Vec::new()
        })
        .children(
            if w.pid.show_pipes && !w.pid.locked(crate::views::layer_kinds::L_PIPES) {
                let mut v = super::bubbles::pipe_handles(w, plant, this.clone(), cx);
                v.extend(super::pipe_marks::waypoints(w, plant, this.clone(), cx));
                v
            } else {
                Vec::new()
            },
        )
        .children(
            if w.show_instruments && w.pid.show_pipes && w.pid.show_pipe_sensors {
                super::bubbles::on_pipes(w, plant, this.clone(), cx)
            } else {
                Vec::new()
            },
        )
        .children(guides(w))
        .children(super::drawing_input::input(w, plant, this, cx))
}

/// Líneas a las que se pega lo que se arrastra.
fn guides(w: &PlantWindow) -> Option<SnapIndicator> {
    let (_, _, s) = w.drag_snap()?;
    let lines: Vec<Guide> = s
        .vertical
        .map(|x| Guide::Vertical(scale::len(x)))
        .into_iter()
        .chain(s.horizontal.map(|y| Guide::Horizontal(scale::len(y))))
        .collect();
    (!lines.is_empty()).then(|| SnapIndicator::new(lines, w.viewport))
}

fn equipment(
    w: &PlantWindow,
    plant: &Plant,
    e: &Equipment,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let view = w.viewport;
    let (dx, dy) = w.drag_offset_mm(&e.id);
    let (x, y) = view.to_view(scale::to_canvas(brew_core::PositionMm {
        x: e.position.x + dx,
        y: e.position.y + dy,
    }));
    let size = w.resize_preview(&e.id, e.size);
    let (bw, bh) = (
        scale::len(size.width) * view.zoom,
        scale::len(size.height) * view.zoom,
    );
    let picked = w.selection().contains(&e.id);
    // El recipiente bajo lo que se arrastra se resalta: ahí queda anclado al soltar.
    let chosen =
        picked || w.measure_from.as_ref() == Some(&e.id) || w.drag_host().as_ref() == Some(&e.id);
    let primary = w.selected.as_ref() == Some(&e.id) && w.selection().len() == 1;
    let id = e.id.clone();
    let press = this.clone();
    let focus = w.focus.clone();
    let layer_locked = w.pid.locked(crate::views::layer_kinds::L_EQUIPMENT);
    let grip = (primary && w.tool == Tool::Select && !e.style.locked && !layer_locked)
        .then(|| handle(e, this.clone(), cx));
    // Capa «Equipos» apagada: la caja queda vacía y sin clics; sus burbujas siguen su capa.
    let fig = if !w.pid.show_equipment {
        gpui::div()
    } else if w.show_symbols {
        figure::symbol(e, &plant.project, chosen, (bw, bh), view.zoom, cx)
    } else {
        figure::body(e, chosen, (bw, bh), view.zoom, cx)
    };
    let bubbles = if w.show_instruments {
        super::bubbles::bubbles(plant, e, (bw, bh), this.clone(), cx)
    } else {
        Vec::new()
    };
    fig.absolute()
        .left(px(x))
        .top(px(y))
        .w(px(bw))
        .h(px(bh))
        // Con la mano el clic pasa al plano, que mueve la vista.
        .when(
            w.tool != Tool::Hand && w.pid.show_equipment && !layer_locked,
            |body| {
                let (up, up_id) = (press.clone(), id.clone());
                body.cursor_grab()
                    // Soltar sobre el destino termina una señal arrastrada desde su origen.
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                        up.update(cx, |w, cx| {
                            if w.signal_release(up_id.clone()) {
                                cx.notify();
                            }
                        })
                    })
                    .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        cx.stop_propagation();
                        // El foco vuelve a la ventana para que sirvan las flechas y Supr.
                        window.focus(&focus, cx);
                        let add = ev.modifiers.shift || ev.modifiers.control;
                        press.update(cx, |w, cx| {
                            w.press_equipment(id.clone(), xy(ev.position), add);
                            cx.notify();
                        })
                    })
            },
        )
        .when(w.pid.show_equipment, |body| {
            body.child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(-24.0))
                    .whitespace_nowrap()
                    .child(Badge::new(e.tag.clone()).tone(state_tone(e.state)).dot()),
            )
        })
        .children(
            crate::views::readout::equipment_readings(plant, &e.id)
                .filter(|_| w.pid.show_readings)
                .map(|r| {
                    // Lecturas en vivo bajo el equipo, de tamaño fijo como la etiqueta.
                    div()
                        .absolute()
                        .left_0()
                        .top(px(bh + 4.0))
                        .text_xs()
                        .whitespace_nowrap()
                        .text_color(colors.fg)
                        .child(r)
                }),
        )
        .when(w.tool == Tool::Connect && !layer_locked, |body| {
            body.children(ports(w, e, (bw, bh), this, cx))
        })
        .children(bubbles)
        .children(grip)
        .when(primary, |body| {
            body.child(TransformHandles::new(Frame::new(0.0, 0.0, bw, bh)))
        })
}

/// Asa de la esquina inferior derecha: arrastrarla cambia el tamaño.
fn handle(e: &Equipment, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let id = e.id.clone();
    div()
        .id(format!("asa-{}", e.id))
        .absolute()
        .right(px(-GRIP / 2.0))
        .bottom(px(-GRIP / 2.0))
        .size(px(GRIP))
        .bg(colors.accent)
        .border_1()
        .border_color(colors.bg)
        .cursor(gpui::CursorStyle::ResizeUpLeftDownRight)
        .on_mouse_down(MouseButton::Left, move |ev, _, cx| {
            cx.stop_propagation();
            this.update(cx, |w, cx| {
                w.press_handle(id.clone(), xy(ev.position));
                cx.notify();
            })
        })
}

/// Entradas y salidas repartidas en su lado, según el giro y el espejo del equipo (sin girar,
/// entradas a la izquierda y salidas a la derecha).
fn ports(
    w: &PlantWindow,
    e: &Equipment,
    (width, height): (f32, f32),
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    let colors = &cx.theme().colors;
    let wiring_from = match &w.gesture {
        Gesture::Wiring { from, .. } => Some(from.clone()),
        _ => None,
    };
    [PortDirection::In, PortDirection::Out]
        .into_iter()
        .flat_map(|direction| {
            let side: Vec<_> = e
                .ports
                .iter()
                .filter(|p| p.direction == direction)
                .collect();
            let n = side.len() as f32;
            side.into_iter()
                .enumerate()
                .map(move |(i, p)| (direction, i as f32, n, p))
        })
        .map(|(direction, i, n, p)| {
            let out = direction == PortDirection::Out;
            let at = PortRef {
                element_id: e.id.clone(),
                port_id: p.id.clone(),
            };
            let lit = wiring_from.as_ref() == Some(&at);
            let press = this.clone();
            let t = (i + 1.0) / (n + 1.0);
            let side = orient::port_side(e.style.rotation, e.style.mirrored, out);
            let dot = div()
                .id(format!("puerto-{}-{}", e.id, p.id))
                .absolute()
                .size(px(DOT))
                .rounded_full()
                .border_1()
                .border_color(colors.bg)
                .bg(if lit { colors.accent } else { colors.fg_muted })
                .cursor_crosshair()
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    cx.stop_propagation();
                    press.update(cx, |w, cx| {
                        w.press_port(at.clone(), out);
                        cx.notify();
                    })
                });
            let (along_h, along_w) = (height * t - DOT / 2.0, width * t - DOT / 2.0);
            let dot = match side {
                Side::Left => dot.left(px(-DOT / 2.0)).top(px(along_h)),
                Side::Right => dot.right(px(-DOT / 2.0)).top(px(along_h)),
                Side::Top => dot.top(px(-DOT / 2.0)).left(px(along_w)),
                Side::Bottom => dot.bottom(px(-DOT / 2.0)).left(px(along_w)),
            };
            dot.into_any_element()
        })
        .collect()
}
