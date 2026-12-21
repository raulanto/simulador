//! Piezas de los pasos: campo de texto con su etiqueta y error, número, interruptor y elección.
//! Cada control cambia `setup.np` con una función simple.

use brew_core::setup::NewProject;
use ely_gpui_component::forms::{Choice, FormField, Input, NumberInput, Switch};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;

type Set<T> = fn(&mut NewProject, T);

fn update<T: 'static>(
    this: &Entity<PlantWindow>,
    f: Set<T>,
) -> impl Fn(T, &mut gpui::Window, &mut App) + 'static {
    let this = this.clone();
    move |v, _, cx| {
        this.update(cx, |w, cx| {
            w.take_texts(cx);
            f(&mut w.setup.np, v);
            cx.notify();
        })
    }
}

/// El error del dominio para la clave `key`, si lo hay.
fn error(w: &PlantWindow, key: &str) -> Option<String> {
    w.setup
        .errors
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, t)| t.clone())
}

fn framed(
    w: &PlantWindow,
    key: &'static str,
    label: &'static str,
    help: &'static str,
) -> FormField {
    let f = FormField::new(format!("campo-{key}"), label).description(help);
    match error(w, key) {
        Some(e) => f.error(e),
        None => f,
    }
}

/// Campo de texto `np-…` con la clave de error `key`.
pub fn text(
    w: &PlantWindow,
    field: &str,
    key: &'static str,
    label: &'static str,
    help: &'static str,
) -> impl IntoElement {
    framed(w, key, label, help).children(w.form.field(field).map(Input::new))
}

pub struct Num {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub range: (f64, f64),
    pub step: f64,
    pub suffix: &'static str,
}

pub fn number(
    w: &PlantWindow,
    this: &Entity<PlantWindow>,
    n: Num,
    value: f64,
    f: Set<f64>,
) -> impl IntoElement {
    framed(w, n.key, n.label, n.help).child(
        NumberInput::new(format!("num-{}", n.key), value)
            .range(n.range.0, n.range.1)
            .step(n.step)
            .suffix(div().text_xs().child(n.suffix))
            .on_commit(update(this, f)),
    )
}

pub fn switch(
    this: &Entity<PlantWindow>,
    key: &'static str,
    label: &'static str,
    on: bool,
    f: Set<bool>,
) -> impl IntoElement {
    Switch::new(format!("sw-{key}"), on)
        .label(label)
        .on_change(update(this, f))
}

pub fn choose(
    w: &PlantWindow,
    this: &Entity<PlantWindow>,
    (key, label, help): (&'static str, &'static str, &'static str),
    choices: Vec<Choice>,
    selected: String,
    f: Set<String>,
) -> impl IntoElement {
    let set = update(this, f);
    framed(w, key, label, help).child(
        crate::views::form::select(format!("sel-{key}"), choices, None, "Sin opciones")
            .selected(selected)
            .on_change(move |v, window, cx| set(v.to_string(), window, cx)),
    )
}

/// Dos columnas de campos.
pub fn grid(items: Vec<gpui::AnyElement>) -> impl IntoElement {
    div().grid().grid_cols(2).gap_4().children(items)
}
