//! Sección «Diseño» del inspector: marco exacto en mm, forma, relleno, borde, opacidad,
//! visible, bloqueado y restricciones respecto del recipiente. También el aspecto de cada
//! tubería. Usa `NumberInput`, `Select`, `Switch`, `color_well` y `ConstraintsEditor` de Ely.

use brew_core::{Equipment, Line, Plant, Shape};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    canvas::color_well,
    forms::{Choice, NumberInput, Select, Switch},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{App, Entity, Hsla, IntoElement, ParentElement, Styled, div};

use super::act;
use super::pins::constraints;
use crate::app::PlantWindow;
use crate::theme::{from_hsla, user_color};

fn label(text: &'static str, cx: &App) -> impl IntoElement {
    div()
        .w_20()
        .flex_none()
        .text_sm()
        .text_color(cx.theme().colors.fg_muted)
        .child(text)
}

fn line(text: &'static str, cx: &App) -> gpui::Div {
    div().flex().items_center().gap_2().child(label(text, cx))
}

/// Campo numérico en mm con un decimal.
fn mm(
    key: String,
    value: f64,
    on: impl Fn(&mut PlantWindow, f64) + 'static,
    this: &Entity<PlantWindow>,
) -> impl IntoElement {
    let this = this.clone();
    div().flex_1().min_w_0().child(
        NumberInput::new(key, value)
            .precision(1)
            .step(1.0)
            .suffix("mm")
            .on_commit(move |v, _, cx| {
                this.update(cx, |w, cx| {
                    on(w, v);
                    cx.notify();
                })
            }),
    )
}

pub fn design(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let id = e.id.clone();
    let field = |name: &str| format!("{name}-{}", e.id);
    let frame = |name: &str,
                 value: f64,
                 set: fn(&mut brew_core::PositionMm, &mut brew_core::SizeMm, f64)| {
        let id = id.clone();
        mm(
            field(name),
            value,
            move |w, v| w.reframe(&id, |p, s| set(p, s, v)),
            this,
        )
    };
    let restyle = |change: fn(&mut brew_core::Style, f64)| {
        let (id, this) = (id.clone(), this.clone());
        move |v: f64, _: &mut gpui::Window, cx: &mut App| {
            this.update(cx, |w, cx| {
                w.restyle(&id, |s| change(s, v));
                cx.notify();
            })
        }
    };
    let pick = |fill: bool| {
        let (id, this) = (id.clone(), this.clone());
        move |c: Hsla, _: &mut gpui::Window, cx: &mut App| {
            this.update(cx, |w, cx| {
                let c = Some(from_hsla(c));
                w.restyle(&id, |s| if fill { s.fill = c } else { s.stroke = c });
                cx.notify();
            })
        }
    };
    let s = &e.style;
    let fill = s.fill.map_or(colors.surface, user_color);
    let stroke = s.stroke.map_or(colors.border, user_color);
    let shape = {
        let (id, this) = (id.clone(), this.clone());
        Select::new(
            field("forma"),
            Shape::ALL.map(|k| Choice::new(format!("{k:?}"), k.label())),
        )
        .selected(format!("{:?}", s.shape))
        .on_change(move |v, _, cx| {
            let Some(k) = Shape::ALL
                .into_iter()
                .find(|k| format!("{k:?}") == v.as_ref())
            else {
                return;
            };
            this.update(cx, |w, cx| {
                w.restyle(&id, |s| s.shape = k);
                cx.notify();
            })
        })
    };
    let switch = |name: &'static str, on: bool, set: fn(&mut brew_core::Style, bool)| {
        let (id, this) = (id.clone(), this.clone());
        Switch::new(field(name), on)
            .label(name)
            .on_change(move |v, _, cx| {
                this.update(cx, |w, cx| {
                    w.restyle(&id, |s| set(s, v));
                    cx.notify();
                })
            })
    };
    let reset = Button::new(field("tema"), "Colores del tema")
        .variant(ButtonVariant::Ghost)
        .on_click(act(this, {
            let id = id.clone();
            move |w| {
                w.restyle(&id, |s| {
                    s.fill = None;
                    s.stroke = None;
                })
            }
        }));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .pt_2()
        .border_t_1()
        .border_color(colors.border)
        .child(Heading::h4("Diseño"))
        .child(line("X", cx).child(frame("x", e.position.x, |p, _, v| p.x = v)))
        .child(line("Y", cx).child(frame("y", e.position.y, |p, _, v| p.y = v)))
        .child(line("Ancho", cx).child(frame("ancho", e.size.width, |_, s, v| s.width = v)))
        .child(line("Alto", cx).child(frame("alto", e.size.height, |_, s, v| s.height = v)))
        .child(line("Forma", cx).child(div().flex_1().child(shape)))
        .child(
            line("Radio", cx).child(
                div().flex_1().child(
                    NumberInput::new(field("radio"), s.radius_mm)
                        .range(0.0, 10_000.0)
                        .precision(0)
                        .suffix("mm")
                        .on_commit(restyle(|s, v| s.radius_mm = v)),
                ),
            ),
        )
        .child(
            line("Relleno", cx)
                .child(color_well(cx, field("relleno").into(), fill, pick(true)))
                .child(label("Borde", cx))
                .child(color_well(cx, field("borde").into(), stroke, pick(false))),
        )
        .child(div().child(reset))
        .child(
            line("Grosor", cx).child(
                div().flex_1().child(
                    NumberInput::new(field("grosor"), s.stroke_mm)
                        .range(0.0, 1000.0)
                        .precision(0)
                        .suffix("mm")
                        .on_commit(restyle(|s, v| s.stroke_mm = v)),
                ),
            ),
        )
        .child(
            line("Opacidad", cx).child(
                div().flex_1().child(
                    NumberInput::new(field("opacidad"), s.opacity * 100.0)
                        .range(0.0, 100.0)
                        .step(5.0)
                        .suffix("%")
                        .on_commit(restyle(|s, v| s.opacity = v / 100.0)),
                ),
            ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_3()
                .child(switch("Punteado", s.line == Line::Dashed, |s, v| {
                    s.line = if v { Line::Dashed } else { Line::Solid }
                }))
                .child(switch("Visible", !s.hidden, |s, v| s.hidden = !v))
                .child(switch("Bloqueado", s.locked, |s, v| s.locked = v)),
        )
        .children(constraints(e, plant, this, cx))
}
