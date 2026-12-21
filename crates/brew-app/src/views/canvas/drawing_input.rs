//! Entrada de las herramientas del P&ID sobre el plano: la capa que toma los clics al dibujar
//! un área o una anotación, las franjas de las reglas desde donde se arrastra una guía (un clic
//! suelto no hace nada) y las asas de
//! las guías para arrastrarlas (soltarla sobre la regla la quita).

use brew_core::Plant;
use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, Styled, div, px,
};

use crate::app::{PlantWindow, pid};
use crate::scale::{self, xy};

/// Grosor de la regla de Ely, en px.
pub fn ruler_px(cx: &App) -> f32 {
    f32::from(cx.theme().canvas().ruler.to_pixels(px(16.0)))
}

pub fn input(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let mut out = Vec::new();
    if pid::draws(w.tool) {
        let (down, hover) = (this.clone(), this.clone());
        out.push(
            div()
                .id("captura-dibujo")
                .absolute()
                .inset_0()
                .cursor_crosshair()
                .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    cx.stop_propagation();
                    down.update(cx, |w, cx| {
                        w.pid_click(xy(ev.position), ev.click_count >= 2, cx);
                        cx.notify();
                    });
                    pid::focus_inline(&down, window, cx);
                })
                .on_mouse_move(move |ev, _, cx| {
                    hover.update(cx, |w, cx| {
                        w.pid_hover(xy(ev.position));
                        cx.notify();
                    })
                })
                .into_any_element(),
        );
    }
    if !w.pid.show_guides {
        return out;
    }
    let r = ruler_px(cx);
    for vertical in [true, false] {
        let this = this.clone();
        let strip = div()
            .id(if vertical {
                "regla-arriba"
            } else {
                "regla-izquierda"
            })
            .absolute()
            .top_0()
            .left_0()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |ev, _, cx| {
                cx.stop_propagation();
                this.update(cx, |w, cx| {
                    w.pid.ruler_press = Some((vertical, xy(ev.position)));
                    cx.notify();
                })
            });
        let strip = if vertical {
            strip.left(px(r)).right_0().h(px(r))
        } else {
            strip.top(px(r)).bottom_0().w(px(r))
        };
        out.push(strip.into_any_element());
    }
    let guides_locked = w.pid.locked(crate::views::layer_kinds::L_GUIDES);
    for (i, g) in plant
        .project
        .drawing
        .guides
        .iter()
        .enumerate()
        .filter(|_| !guides_locked)
    {
        let at = match w.pid.guide_drag {
            Some((k, at)) if k == i => at,
            _ => g.at_mm,
        };
        let (x, y) = w
            .viewport
            .to_view(scale::to_canvas(brew_core::PositionMm { x: at, y: at }));
        let this = this.clone();
        let grip = div()
            .id(format!("guia-{i}"))
            .absolute()
            .bg(colors.accent)
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                cx.stop_propagation();
                this.update(cx, |w, cx| {
                    w.pid.guide_drag = Some((i, at));
                    cx.notify();
                })
            });
        let grip = if g.vertical {
            grip.left(px(x - 4.0))
                .top_0()
                .w(px(8.0))
                .h(px(r))
                .cursor(gpui::CursorStyle::ResizeLeftRight)
        } else {
            grip.top(px(y - 4.0))
                .left_0()
                .h(px(8.0))
                .w(px(r))
                .cursor(gpui::CursorStyle::ResizeUpDown)
        };
        out.push(grip.into_any_element());
    }
    out
}
