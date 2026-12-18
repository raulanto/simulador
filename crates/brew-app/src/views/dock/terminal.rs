//! Vista «Consola»: entrada de órdenes arriba (historial con ↑ ↓ y Tab para completar) y las
//! respuestas debajo, lo más nuevo primero.

use ely_gpui_component::{
    forms::{Down, Input, TextInput, Up},
    primitives::{Icon, IconName},
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::app::PlantWindow;
use crate::app::dock::{Said, Tab};

/// Pone en la entrada la orden anterior (`older`) o la siguiente del historial.
fn recall(
    this: &Entity<PlantWindow>,
    text: &Entity<TextInput>,
    tab: u32,
    older: bool,
    cx: &mut App,
) {
    if let Some(line) = this.update(cx, |w, _| w.recall(tab, older)) {
        text.update(cx, |t, cx| t.set_text(line, cx));
    }
    cx.stop_propagation();
}

/// Tab completa la orden o el tag que se está escribiendo.
fn complete(this: &Entity<PlantWindow>, text: &Entity<TextInput>, ev: &KeyDownEvent, cx: &mut App) {
    if ev.keystroke.key != "tab" || ev.keystroke.modifiers.modified() {
        return;
    }
    let line = text.read(cx).text().to_string();
    let done = this
        .read(cx)
        .plant
        .as_ref()
        .ok()
        .and_then(|p| brew_core::console::complete(&line, &p.project));
    if let Some(done) = done {
        text.update(cx, |t, cx| t.set_text(done, cx));
    }
    cx.stop_propagation();
}

pub fn terminal(t: &Tab, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = cx.theme().colors.clone();
    // Cada orden con sus respuestas, en su orden; los bloques, del más nuevo al más viejo.
    let mut blocks: Vec<Vec<&Said>> = Vec::new();
    for s in &t.said {
        match (s, blocks.last_mut()) {
            (Said::Typed(_), _) | (_, None) => blocks.push(vec![s]),
            (_, Some(b)) => b.push(s),
        }
    }
    let lines = blocks.into_iter().rev().flatten().map(|s| {
        let (text, color) = match s {
            Said::Typed(l) => (format!("› {l}"), colors.fg),
            Said::Answer(a) => (format!("  {a}"), colors.fg_muted),
            Said::Error(e) => (format!("  {e}"), colors.danger),
        };
        div().whitespace_nowrap().child(text).text_color(color)
    });
    let hint = t.said.is_empty().then(|| {
        div()
            .text_color(colors.fg_muted)
            .child("Escribe una orden, por ejemplo «encender P-101» o «ayuda». ↑ ↓ recorren el historial y Tab completa.")
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .children(t.fields.as_ref().map(|f| {
            let id = t.id;
            let (up, down, tab) = (
                (this.clone(), f.text.clone()),
                (this.clone(), f.text.clone()),
                (this.clone(), f.text.clone()),
            );
            div()
                .capture_action(move |_: &Up, _, cx| recall(&up.0, &up.1, id, true, cx))
                .capture_action(move |_: &Down, _, cx| recall(&down.0, &down.1, id, false, cx))
                .capture_key_down(move |ev: &KeyDownEvent, _, cx| complete(&tab.0, &tab.1, ev, cx))
                .child(Input::new(&f.text).prefix(Icon::new(IconName::ChevronRight)))
        }))
        .child(
            div()
                .id(("consola", t.id as usize))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .font_family("monospace")
                .text_sm()
                .children(hint)
                .children(lines),
        )
}
