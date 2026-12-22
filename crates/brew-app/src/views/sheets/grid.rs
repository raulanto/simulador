//! Cuadrícula propia de la hoja: la de Ely calcula con su propio motor y aquí cada celda va por
//! el del dominio (TAG, variables, otras hojas). Clic elige, Mayús+clic estira el rango, doble
//! clic pasa a la barra; con el foco en la cuadrícula: flechas, Intro (a la barra), Supr,
//! Ctrl+C y Ctrl+V.

use std::collections::BTreeMap;

use brew_core::formula::{Spreadsheet, Value, cell_name, col_name};
use ely_gpui_component::{primitives::Tooltip, theme::ActiveTheme};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use crate::app::PlantWindow;
use crate::app::formulas::SHEET_BAR;
use crate::views::formulas::{shown, why};

const CELL_W: f32 = 104.0;
const HEAD_W: f32 = 44.0;
const ROW_H: f32 = 26.0;

fn keys(
    this: &Entity<PlantWindow>,
) -> impl Fn(&gpui::KeyDownEvent, &mut gpui::Window, &mut App) + 'static {
    let this = this.clone();
    move |ev, window, cx| {
        let k = &ev.keystroke;
        let m = &k.modifiers;
        let ctrl = m.control || m.platform;
        this.update(cx, |w, cx| {
            match (ctrl, k.key.as_str()) {
                (false, "up") => w.sheet_move(0, -1, m.shift, cx),
                (false, "down") => w.sheet_move(0, 1, m.shift, cx),
                (false, "left") => w.sheet_move(-1, 0, m.shift, cx),
                (false, "right" | "tab") => w.sheet_move(1, 0, m.shift, cx),
                (false, "delete" | "backspace") => w.sheet_clear(cx),
                (true, "c") => w.sheet_copy(cx),
                (true, "v") => w.sheet_paste(cx),
                (false, "enter" | "f2") => {
                    if let Some(f) = w.form.field(SHEET_BAR) {
                        let h = f.read(cx).focus().clone();
                        window.focus(&h, cx);
                    }
                }
                _ => return,
            };
            cx.stop_propagation();
            cx.notify();
        });
    }
}

pub(super) fn grid(
    w: &PlantWindow,
    s: &Spreadsheet,
    values: &BTreeMap<(u32, u32), Value>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let (c0, r0, c1, r1) = w.formulas.range();
    let at = w.formulas.at;
    let head = |text: String| {
        div()
            .flex_none()
            .h(px(ROW_H))
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .text_color(colors.fg_muted)
            .bg(colors.sunken)
            .border_r_1()
            .border_b_1()
            .border_color(colors.border)
            .child(text)
    };
    let header = div()
        .flex()
        .child(head(String::new()).w(px(HEAD_W)))
        .children((0..s.cols).map(|c| head(col_name(c)).w(px(CELL_W))));
    let rows = (0..s.rows).map(|r| {
        div()
            .flex()
            .child(head(format!("{}", r + 1)).w(px(HEAD_W)))
            .children((0..s.cols).map(|c| {
                let raw = s.get(c, r);
                let v = values.get(&(c, r));
                let text = v.map_or(String::new(), |v| shown(v, ""));
                let error = v.and_then(why);
                let picked = (c0..=c1).contains(&c) && (r0..=r1).contains(&r);
                let numeric = matches!(v, Some(Value::Num(_)));
                let this = this.clone();
                let focus = w.formulas.grid_focus.clone();
                let tip = match (raw, &error) {
                    (_, Some(e)) => Some(format!("{}: {e}", cell_name(c, r))),
                    (Some(raw), None) if raw.starts_with('=') => {
                        Some(format!("{} {raw}", cell_name(c, r)))
                    }
                    _ => None,
                };
                div()
                    .id(format!("celda-{c}-{r}"))
                    .flex_none()
                    .w(px(CELL_W))
                    .h(px(ROW_H))
                    .px_1()
                    .flex()
                    .items_center()
                    .when(numeric, |d| d.justify_end())
                    .overflow_hidden()
                    .text_sm()
                    .border_r_1()
                    .border_b_1()
                    .border_color(colors.border)
                    .when(picked, |d| d.bg(colors.selection))
                    .when((c, r) == at, |d| d.border_2().border_color(colors.focus))
                    .when(error.is_some(), |d| d.text_color(colors.danger))
                    .when_some(tip, |d, t| d.tooltip(Tooltip::text(t)))
                    .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        if let Some(h) = &focus {
                            window.focus(h, cx);
                        }
                        let twice = ev.click_count >= 2;
                        let shift = ev.modifiers.shift;
                        this.update(cx, |w, cx| {
                            w.sheet_select(c, r, shift, cx);
                            if twice && let Some(f) = w.form.field(SHEET_BAR) {
                                let h = f.read(cx).focus().clone();
                                window.focus(&h, cx);
                            }
                            cx.notify();
                        });
                    })
                    .child(text)
            }))
    });
    let mut body = div()
        .id("hoja-cuadricula")
        .flex()
        .flex_col()
        .max_h(px(560.0))
        .overflow_scroll()
        .border_1()
        .border_color(colors.border)
        .rounded_md()
        .on_key_down(keys(this));
    if let Some(h) = &w.formulas.grid_focus {
        body = body.track_focus(h);
    }
    body.child(header).children(rows).into_any_element()
}
