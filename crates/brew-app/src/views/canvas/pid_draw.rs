//! Lo que el P&ID agrega al plano: áreas (polígono punteado con relleno tenue y etiqueta
//! código – nombre), líneas de señal ISA-5.1 entre burbujas y equipos, anotaciones (texto,
//! llamada, cota y nube de revisión) y la vista previa del trazo con la herramienta en curso.

use brew_core::drawing::{AnnotationKind, SignalKind};
use brew_core::{ElementId, Plant, PositionMm};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    div, prelude::FluentBuilder, px,
};

use super::stroke::{Pattern, Stroke};
use crate::app::pid::{Inline, focus_inline};
use crate::app::pid_form::{AREA_NAME, MARK_TEXT};
use crate::app::{PlantWindow, Tool};
use crate::scale::{self, format_length};
use crate::theme::user_color;
use ely_gpui_component::forms::Input;

fn to_px(w: &PlantWindow, p: PositionMm) -> (f32, f32) {
    w.viewport.to_view(scale::to_canvas(p))
}

/// Centro de un equipo o de la burbuja de un sensor, en px.
fn end(w: &PlantWindow, plant: &Plant, id: &ElementId) -> Option<(f32, f32)> {
    if let Some(s) = plant.project.sensor(id) {
        return super::bubbles::center(w, plant, s);
    }
    let e = plant.project.equipment(id).filter(|e| w.shows(plant, e))?;
    let (dx, dy) = w.drag_offset_mm(&e.id);
    Some(to_px(
        w,
        PositionMm {
            x: e.position.x + dx + e.size.width / 2.0,
            y: e.position.y + dy + e.size.height / 2.0,
        },
    ))
}

/// Festón de la nube de revisión alrededor del rectángulo `a`–`b`.
fn cloud(a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
    let (x0, y0, x1, y1) = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)];
    let mut out = Vec::new();
    for c in corners.windows(2) {
        let (dx, dy) = (c[1].0 - c[0].0, c[1].1 - c[0].1);
        let len = dx.hypot(dy).max(1.0);
        let n = (len / 16.0).ceil().max(1.0) as usize;
        let (nx, ny) = (dy / len, -dx / len);
        for k in 0..n {
            for j in 0..=6 {
                let t = (k as f32 + j as f32 / 6.0) / n as f32;
                let bump = (j as f32 / 6.0 * std::f32::consts::PI).sin() * 5.0;
                out.push((c[0].0 + dx * t + nx * bump, c[0].1 + dy * t + ny * bump));
            }
        }
    }
    out
}

pub fn strokes(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<Stroke> {
    let colors = &cx.theme().colors;
    let d = &plant.project.drawing;
    let mut out = Vec::new();
    if w.pid.show_areas {
        for a in d.areas.iter().filter(|a| !a.hidden) {
            let color = a.color.map(user_color).unwrap_or(colors.accent);
            let pts = a.points.iter().map(|p| to_px(w, *p)).collect();
            let picked = w.form.pid.area.as_ref() == Some(&a.id);
            out.push(
                Stroke::line(pts, if picked { 2.5 } else { 1.5 }, color)
                    .dashed()
                    .closed(Some(color.opacity(0.04))),
            );
        }
    }
    if w.pid.show_signals {
        for l in &d.signals {
            let (Some(a), Some(b)) = (end(w, plant, &l.from), end(w, plant, &l.to)) else {
                continue;
            };
            // En escuadra: horizontal y luego vertical.
            let mut s = Stroke::line(vec![a, (b.0, a.1), b], 1.2, colors.fg);
            s.pattern = match l.kind {
                SignalKind::Process => Pattern::Solid,
                k => Pattern::Signal(k),
            };
            out.push(s);
        }
    }
    if w.pid.show_notes {
        for n in &d.annotations {
            let pts: Vec<_> = n.points.iter().map(|p| to_px(w, *p)).collect();
            match (n.kind, pts.as_slice()) {
                (AnnotationKind::Callout, [a, b, ..]) => {
                    out.push(Stroke::line(vec![*a, *b], 1.0, colors.fg));
                    out.push(Stroke::rect(
                        (a.0 - 2.0, a.1 - 2.0),
                        (a.0 + 2.0, a.1 + 2.0),
                        2.0,
                        colors.fg,
                    ));
                }
                (AnnotationKind::Dimension, [a, b, ..]) => {
                    out.push(Stroke::line(vec![*a, *b], 1.0, colors.fg));
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let l = dx.hypot(dy).max(1.0);
                    let (nx, ny) = (-dy / l * 6.0, dx / l * 6.0);
                    for p in [a, b] {
                        out.push(Stroke::line(
                            vec![(p.0 - nx, p.1 - ny), (p.0 + nx, p.1 + ny)],
                            1.0,
                            colors.fg,
                        ));
                    }
                }
                (AnnotationKind::Cloud, [a, b, ..]) => {
                    out.push(Stroke::line(cloud(*a, *b), 1.2, colors.danger));
                }
                _ => {}
            }
        }
    }
    // Vista previa del trazo en curso.
    let mut draft: Vec<_> = w.pid.draw.iter().map(|p| to_px(w, *p)).collect();
    if !draft.is_empty() {
        if let Some(h) = w.pid.hover {
            draft.push(to_px(w, h));
        }
        let preview = match (w.tool, draft.as_slice()) {
            (Tool::Area | Tool::Annotate(AnnotationKind::Cloud), [a, b, ..]) => {
                Stroke::rect(*a, *b, 1.5, colors.accent).dashed()
            }
            _ => Stroke::line(draft, 1.5, colors.accent).dashed(),
        };
        out.push(preview);
    }
    out
}

fn label(at: (f32, f32), color: gpui::Hsla, text: String) -> gpui::Div {
    div()
        .absolute()
        .left(px(at.0))
        .top(px(at.1))
        .px_1()
        .text_xs()
        .whitespace_nowrap()
        .text_color(color)
        .child(text)
}

/// Editor de texto en sitio: Intro guarda (con deshacer), salir del campo cancela.
/// Editor en sitio. En el texto de una anotación (varias líneas) Intro guarda y Mayús+Intro
/// abre otra línea; el nombre de un área es de una línea.
fn editor(
    w: &PlantWindow,
    key: &'static str,
    at: (f32, f32),
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Option<AnyElement> {
    let f = w.form.field(key)?;
    let colors = &cx.theme().colors;
    let multi = key == MARK_TEXT;
    let save = this.clone();
    Some(
        div()
            .when(multi, |d| {
                d.capture_action(move |_: &ely_gpui_component::forms::Enter, _, cx| {
                    cx.stop_propagation();
                    save.update(cx, |w, cx| {
                        w.commit_text(key, cx);
                        cx.notify();
                    })
                })
            })
            .absolute()
            .left(px(at.0))
            .top(px(at.1 - 4.0))
            .w(px(240.0))
            .flex()
            .flex_col()
            .gap_1()
            .child(Input::new(f))
            .child(div().text_xs().text_color(colors.fg_muted).child(if multi {
                "Intro guarda · Mayús+Intro otra línea · clic fuera cancela"
            } else {
                "Intro guarda · clic fuera cancela"
            }))
            .into_any_element(),
    )
}

pub fn labels(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let d = &plant.project.drawing;
    let mut out = Vec::new();
    if w.pid.show_areas {
        for a in d.areas.iter().filter(|a| !a.hidden) {
            let (min, _) = a.bounds();
            let color = a.color.map(user_color).unwrap_or(colors.accent);
            let (id, this) = (a.id.clone(), this.clone());
            let lock = if a.locked { " · bloqueada" } else { "" };
            if w.pid.editing == Some(Inline::Area(a.id.clone())) {
                out.extend(editor(w, AREA_NAME, to_px(w, min), &this, cx));
                continue;
            }
            out.push(
                label(
                    to_px(w, min),
                    color,
                    format!("{} · {}{lock}", a.title(), a.level.label()),
                )
                .id(format!("etiqueta-{}", a.id))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .cursor_pointer()
                // Un poco hacia dentro del borde, para que no quede pegada a la línea.
                .mt(px(4.0))
                .ml(px(4.0))
                .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    cx.stop_propagation();
                    let double = ev.click_count >= 2;
                    this.update(cx, |w, cx| {
                        if w.pid.locked(crate::views::layer_kinds::L_AREAS) {
                            return;
                        }
                        if double {
                            w.start_inline(Inline::Area(id.clone()), cx);
                        } else {
                            w.pick_area(Some(id.clone()), cx);
                            w.open_drawing_panel();
                        }
                        cx.notify();
                    });
                    focus_inline(&this, window, cx);
                })
                .into_any_element(),
            );
        }
    }
    if !w.pid.show_notes {
        return out;
    }
    for n in &d.annotations {
        let pts: Vec<_> = n.points.iter().map(|p| to_px(w, *p)).collect();
        let (at, text) = match (n.kind, pts.as_slice()) {
            (AnnotationKind::Text, [a, ..]) => (*a, n.text.clone()),
            (AnnotationKind::Callout, [_, b, ..]) => ((b.0 + 2.0, b.1 - 8.0), n.text.clone()),
            (AnnotationKind::Dimension, [a, b, ..]) => {
                let extra = if n.text.is_empty() {
                    String::new()
                } else {
                    format!(" {}", n.text)
                };
                (
                    ((a.0 + b.0) / 2.0 - 20.0, (a.1 + b.1) / 2.0 - 16.0),
                    format!("{}{extra}", format_length(n.length_mm())),
                )
            }
            (AnnotationKind::Cloud, [a, b, ..]) => (
                (a.0.max(b.0) + 4.0, a.1.min(b.1) - 14.0),
                format!("△ {}", n.text),
            ),
            _ => continue,
        };
        // Marca del banco (flecha, conector, FC…): su dibujo a 200 × 120 mm del plano.
        if let (Some(key), Some(p0)) = (&n.symbol, n.points.first()) {
            let p1 = to_px(
                w,
                PositionMm {
                    x: p0.x + 200.0,
                    y: p0.y + 120.0,
                },
            );
            let (bw, bh) = ((p1.0 - at.0).max(4.0), (p1.1 - at.1).max(4.0));
            let marks = super::art::art(key, bw, bh);
            let (bg, ink) = (colors.bg, colors.fg);
            out.push(
                div()
                    .absolute()
                    .left(px(at.0))
                    .top(px(at.1))
                    .w(px(bw))
                    .h(px(bh))
                    .child(
                        gpui::canvas(
                            |_, _, _| {},
                            move |b, _, window, _| {
                                super::symbols::paint(&marks, b, bg, ink, 1.5, window)
                            },
                        )
                        .size_full(),
                    )
                    .into_any_element(),
            );
        }
        let (id, this) = (n.id.clone(), this.clone());
        let picked = w.form.pid.note.as_ref() == Some(&n.id);
        if w.pid.editing == Some(Inline::Note(n.id.clone())) {
            out.extend(editor(w, MARK_TEXT, at, &this, cx));
            continue;
        }
        out.push(
            label(
                at,
                if n.kind == AnnotationKind::Cloud {
                    colors.danger
                } else {
                    colors.fg
                },
                text,
            )
            .id(format!("nota-{}", n.id))
            .when(picked, |d| d.border_1().border_color(colors.accent))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                cx.stop_propagation();
                let double = ev.click_count >= 2;
                this.update(cx, |w, cx| {
                    if w.pid.locked(crate::views::layer_kinds::L_NOTES) {
                        return;
                    }
                    if double {
                        w.start_inline(Inline::Note(id.clone()), cx);
                    } else {
                        w.pick_note(Some(id.clone()), cx);
                        w.open_drawing_panel();
                    }
                    cx.notify();
                });
                focus_inline(&this, window, cx);
            })
            .into_any_element(),
        );
    }
    out
}
