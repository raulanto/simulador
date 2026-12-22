//! Controles que flotan sobre el plano: herramientas arriba a la izquierda, el aviso de la
//! herramienta al lado, la barra del P&ID debajo, el minimapa abajo a la izquierda y el zoom con la escala abajo a la derecha.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton, ToggleGroup, ToggleItem},
    canvas::{AlignmentToolbar, Frame, MiniMap, ZoomControls},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Div, Entity, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder,
    px,
};

use crate::app::{PlantWindow, Side, Tool};
use crate::scale::{self, format_length};

const TOOLS: [(Tool, &str, IconName, &str); 4] = [
    (
        Tool::Select,
        "seleccionar",
        IconName::MousePointer2,
        "Seleccionar y mover (arrastrar)",
    ),
    (Tool::Hand, "mano", IconName::Hand, "Mano: mover la vista"),
    (
        Tool::Connect,
        "conectar",
        IconName::Spline,
        "Conectar: de una salida a una entrada",
    ),
    (
        Tool::Measure,
        "medir",
        IconName::Crosshair,
        "Medir entre dos equipos",
    ),
];

/// Ancho del plano, en px, por debajo del cual el minimapa se oculta y la escala va arriba del zoom.
const NARROW: f32 = 620.0;

/// Caja flotante con el fondo y el borde del tema.
/// Al trazar una señal, el tipo se elige en esta barra flotante (ISA-5.1: el trazo lo dice).
fn signal_bar(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> Option<gpui::AnyElement> {
    use brew_core::drawing::SignalKind;
    if w.tool != Tool::Signal {
        return None;
    }
    let kinds = SignalKind::ALL
        .iter()
        .fold(ToggleGroup::new("senal-tipo-flotante"), |g, k| {
            g.item(ToggleItem::new(k.label()).label(format!("{} {}", k.label(), k.stroke())))
        });
    let pick = this.clone();
    Some(
        float(cx)
            .top(px(148.0))
            .left(px(36.0))
            .text_xs()
            .child("Tipo de señal")
            .child(
                kinds
                    .selected([w.form.pid.signal_kind.label()])
                    .on_change(move |v, _, cx| {
                        let k = SignalKind::ALL
                            .iter()
                            .find(|k| v.first().is_some_and(|x| x.as_ref() == k.label()))
                            .copied();
                        pick.update(cx, |w, cx| {
                            if let Some(k) = k {
                                w.form.pid.signal_kind = k;
                            }
                            cx.notify();
                        })
                    }),
            )
            .into_any_element(),
    )
}

fn float(cx: &App) -> Div {
    let colors = &cx.theme().colors;
    div()
        .absolute()
        .flex()
        .items_center()
        .gap_1()
        .p_1()
        .rounded_md()
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .shadow_md()
}

pub fn controls(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let picked = TOOLS
        .iter()
        .find(|t| t.0 == w.tool)
        .map_or("seleccionar", |t| t.1);
    let pick = this.clone();
    let tools = TOOLS
        .iter()
        .fold(
            ToggleGroup::new("herramientas"),
            |g, (_, value, icon, tip)| g.item(ToggleItem::new(*value).icon(*icon).tooltip(*tip)),
        )
        .selected([picked])
        .on_change(move |values, _, cx| {
            let Some(tool) = values
                .first()
                .and_then(|v| TOOLS.iter().find(|t| t.1 == v.as_ref()))
            else {
                return;
            };
            let tool = tool.0;
            pick.update(cx, |w, cx| {
                w.set_tool(tool);
                cx.notify();
            })
        });
    // En un plano angosto el minimapa taparía el zoom: se oculta hasta que haya lugar.
    let narrow = w.canvas_size.get().0 > 0.0 && w.canvas_size.get().0 < NARROW;
    let flip_map = this.clone();
    let add = this.clone();
    let (flip_inst, flip_sym, flip_lbl) = (this.clone(), this.clone(), this.clone());
    let on = |b: bool| {
        if b {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Ghost
        }
    };
    let palette = div()
        .flex()
        .items_center()
        .gap_1()
        .child(tools)
        .child(
            IconButton::new("minimapa-ver", IconName::Map)
                .tooltip(match (w.show_map, narrow) {
                    (true, true) => {
                        "Minimapa oculto mientras el plano sea angosto; clic para apagarlo"
                    }
                    (true, false) => "Ocultar el minimapa",
                    (false, _) => "Mostrar el minimapa",
                })
                .on_click(move |_, _, cx| {
                    flip_map.update(cx, |w, cx| {
                        w.show_map = !w.show_map;
                        cx.notify();
                    })
                }),
        )
        .child(
            IconButton::new("capa-instrumentos", IconName::Gauge)
                .tooltip(if w.show_instruments {
                    "Capa «Instrumentos»: ocultar las burbujas ISA-5.1"
                } else {
                    "Capa «Instrumentos»: mostrar las burbujas ISA-5.1"
                })
                .variant(on(w.show_instruments))
                .on_click(move |_, _, cx| {
                    flip_inst.update(cx, |w, cx| {
                        w.show_instruments = !w.show_instruments;
                        cx.notify();
                    })
                }),
        )
        .child(
            IconButton::new("capa-designaciones", IconName::Tag)
                .tooltip(if w.show_pipe_labels {
                    "Capa «Designaciones»: ocultar la designación de las líneas"
                } else {
                    "Capa «Designaciones»: mostrar la designación de las líneas"
                })
                .variant(on(w.show_pipe_labels))
                .on_click(move |_, _, cx| {
                    flip_lbl.update(cx, |w, cx| {
                        w.show_pipe_labels = !w.show_pipe_labels;
                        cx.notify();
                    })
                }),
        )
        .child(
            IconButton::new("capa-simbolos", IconName::Box)
                .tooltip(if w.show_symbols {
                    "Capa «Símbolos o cajas»: ver cajas en lugar de símbolos ISO 10628"
                } else {
                    "Capa «Símbolos o cajas»: ver símbolos ISO 10628"
                })
                .variant(on(w.show_symbols))
                .on_click(move |_, _, cx| {
                    flip_sym.update(cx, |w, cx| {
                        w.show_symbols = !w.show_symbols;
                        cx.notify();
                    })
                }),
        )
        .child(
            IconButton::new("agregar", IconName::Plus)
                .tooltip("Agregar: banco de símbolos (y desde ahí, los tipos del catálogo)")
                .on_click(move |_, _, cx| {
                    add.update(cx, |w, cx| {
                        w.show_side = true;
                        w.side = Side::Bank;
                        cx.notify();
                    })
                }),
        );
    let note = w.measurement_text().or_else(|| w.status.clone());
    let note = note.map(|n| {
        float(cx)
            .top(px(112.0))
            .left(px(36.0))
            .max_w(px(720.0))
            .px_2()
            .text_sm()
            .child(div().truncate().child(n))
    });
    let frames: Vec<Frame> = plant
        .project
        .equipment
        .iter()
        .map(|e| {
            let (x, y) = scale::to_canvas(e.position);
            Frame::new(x, y, scale::len(e.size.width), scale::len(e.size.height))
        })
        .collect();
    let on_map = this.clone();
    let map = (w.show_map && !narrow).then(|| {
        float(cx).bottom(px(12.0)).left(px(36.0)).child(
            MiniMap::new("minimapa", frames, w.viewport, w.canvas_size.get()).on_viewport(
                move |v, _, cx| {
                    on_map.update(cx, |w, cx| {
                        w.viewport = v;
                        cx.notify();
                    })
                },
            ),
        )
    });
    let count = w.selection().len();
    let on_align = this.clone();
    let series: Vec<((u32, bool), String)> = [2, 3, 4, 6]
        .into_iter()
        .flat_map(|n| {
            [
                ((n, true), format!("{n} copias a la derecha")),
                ((n, false), format!("{n} copias hacia abajo")),
            ]
        })
        .collect();
    let series = crate::views::rules::menu(
        "duplicar-serie",
        "Duplicar en serie",
        series,
        true,
        &this,
        |w, (n, across), _| w.duplicate_series(n, across),
    );
    let align = (count >= 1).then(|| {
        float(cx)
            .top(px(150.0))
            .left(px(36.0))
            .px_2()
            .child(
                div()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child(format!("{count} elegidos")),
            )
            .when(count >= 2, |f| {
                f.child(
                    AlignmentToolbar::new("alinear", count).on_align(move |how, _, cx| {
                        on_align.update(cx, |w, cx| {
                            w.align(how);
                            cx.notify();
                        })
                    }),
                )
            })
            .child(series)
    });
    let (zoom_to, fit_to, pid_this) = (this.clone(), this.clone(), this);
    let scale_text = format!(
        "Escala: 100 px = {} · cuadrícula {}",
        format_length(scale::mm_per_px(w.viewport.zoom) * 100.0),
        format_length(plant.grid().step_mm)
    );
    let zoom = float(cx)
        .bottom(px(12.0))
        .right(px(12.0))
        .when(narrow, |z| z.flex_col().items_end())
        .child(
            div()
                .px_1()
                .text_xs()
                .whitespace_nowrap()
                .text_color(colors.fg_muted)
                .child(scale_text),
        )
        .child(
            ZoomControls::new("zoom", w.viewport.zoom)
                .on_zoom(move |z, _, cx| {
                    zoom_to.update(cx, |w, cx| {
                        w.set_zoom(z);
                        cx.notify();
                    })
                })
                .on_fit(move |_, cx| {
                    fit_to.update(cx, |w, cx| {
                        w.fit();
                        cx.notify();
                    })
                }),
        );
    // Una sola caja: herramientas y capas arriba, el dibujo P&ID debajo.
    let pid = super::pid_bar::bar(w, &pid_this, div().flex().items_center().gap_1());
    let palette = float(cx)
        .top(px(28.0))
        .left(px(36.0))
        .flex_col()
        .items_start()
        .child(palette)
        .child(pid);
    let mut out = vec![palette.into_any_element(), zoom.into_any_element()];
    out.extend(map.map(IntoElement::into_any_element));
    out.extend(note.map(IntoElement::into_any_element));
    out.extend(signal_bar(w, &pid_this, cx));
    out.extend(align.map(IntoElement::into_any_element));
    out
}
