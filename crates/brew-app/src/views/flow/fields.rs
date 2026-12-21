//! Piezas del inspector por clase: campo numérico y de elección con su etiqueta, la tabla de
//! captura del operador y la tabla de lecturas de un nodo de datos.

use brew_core::{Attribute, ElementId, Plant, Step};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    forms::{Choice, NumberInput},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div, px};

use super::node::{pick, row, section, set};
use crate::app::sequence_window::SequenceWindow;

pub(super) fn number(
    key: &str,
    label: &'static str,
    value: f64,
    (min, max, step): (f64, f64, f64),
    suffix: &'static str,
    (this, id): (&Entity<SequenceWindow>, &ElementId),
    f: impl Fn(&mut Step, f64) + Clone + 'static,
) -> gpui::Div {
    row()
        .child(div().w(px(112.0)).text_sm().child(label))
        .child(
            div().flex_1().child(
                NumberInput::new(format!("{key}-{id}"), value)
                    .range(min, max)
                    .step(step)
                    .suffix(suffix)
                    .on_commit(set(this, id, f)),
            ),
        )
}

pub(super) fn choose(
    key: &str,
    label: &'static str,
    choices: Vec<Choice>,
    selected: String,
    (this, id): (&Entity<SequenceWindow>, &ElementId),
    f: impl Fn(&mut Step, String) + Clone + 'static,
) -> gpui::Div {
    row()
        .child(div().w(px(112.0)).text_sm().child(label))
        .child(
            div().flex_1().child(
                crate::views::form::select(format!("{key}-{id}"), choices, None, "Sin opciones")
                    .selected(selected)
                    .on_change(pick(this, id, f)),
            ),
        )
}

pub(super) fn opt(id: &Option<ElementId>) -> String {
    id.as_ref().map_or("-".into(), |i| i.0.clone())
}

pub(super) fn none_or(v: String) -> Option<ElementId> {
    (v != "-").then(|| ElementId::new(v))
}

pub(super) fn hint(text: &'static str, cx: &App) -> impl IntoElement {
    div()
        .text_xs()
        .text_color(cx.theme().colors.fg_muted)
        .child(text)
}

pub(super) fn click(
    this: &Entity<SequenceWindow>,
    id: &ElementId,
    f: impl Fn(&mut Step) + Clone + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static {
    let inner = set(this, id, move |s, ()| f(s));
    move |_, window, cx| inner((), window, cx)
}

/// Tabla de lo que captura el operador.
pub(super) fn capture(step: &Step, this: &Entity<SequenceWindow>, cx: &App) -> gpui::Div {
    let id = &step.id;
    let presets = [
        "factura",
        "lote del proveedor",
        "caducidad",
        "volumen (L)",
        "temperatura (°C)",
        "observación",
    ];
    section("Captura del operador", cx)
        .children(step.params.fields.iter().enumerate().map(|(k, f)| {
            row()
                .border_b_1()
                .border_color(cx.theme().colors.border)
                .child(div().w_6().text_xs().child(format!("{}", k + 1)))
                .child(div().flex_1().text_sm().child(f.clone()))
                .child(
                    IconButton::new(format!("quitar-campo-{k}"), IconName::Trash2)
                        .tooltip("Quitar")
                        .on_click(click(this, id, move |s| {
                            if k < s.params.fields.len() {
                                s.params.fields.remove(k);
                            }
                        })),
                )
        }))
        .child(row().flex_wrap().children(presets.map(|f| {
            Button::new(format!("campo-{f}"), format!("+ {f}"))
                .variant(ButtonVariant::Ghost)
                .on_click(click(this, id, move |s| {
                    if !s.params.fields.iter().any(|x| x == f) {
                        s.params.fields.push(f.into());
                    }
                }))
        })))
        .child(hint(
            "La secuencia espera a que el operador capture y pulse «Continuar».",
            cx,
        ))
}

/// Tabla de lecturas: cada sensor que espera el nodo, su valor ahora y lo que se pide.
pub(super) fn readings(plant: &Plant, step: &Step, cx: &App) -> gpui::Div {
    let colors = &cx.theme().colors;
    let rows = step.advance.iter().filter_map(|c| {
        let s = plant.project.sensor(c.sensor()?)?;
        Some(
            row()
                .border_b_1()
                .border_color(colors.border)
                .child(div().w_20().text_sm().child(s.tag.clone()))
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .child(crate::views::readout::reading(plant, s)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child(c.describe(&plant.project)),
                ),
        )
    });
    section("Lecturas", cx)
        .child(
            row()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(div().w_20().child("Sensor"))
                .child(div().flex_1().child("Ahora"))
                .child("Espera"),
        )
        .children(rows)
        .child(hint("Agrega o cambia las lecturas en «Condiciones».", cx))
}

/// Atributos que pone un Assign, con atajos para los más comunes.
pub(super) fn attributes(step: &Step, this: &Entity<SequenceWindow>, cx: &App) -> gpui::Div {
    let (p, id) = (&step.params, &step.id);
    let presets = [
        ("estado", "cuarentena"),
        ("vida útil", "12 meses"),
        ("calidad", "A"),
        ("ubicación", "Bodega A"),
    ];
    section("Atributos (Assign)", cx)
        .children(p.assign.iter().enumerate().map(|(k, a)| {
            row()
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .child(format!("{} = {}", a.key, a.value)),
                )
                .child(
                    IconButton::new(format!("quitar-attr-{k}"), IconName::Trash2)
                        .tooltip("Quitar")
                        .on_click(click(this, id, move |s| {
                            if k < s.params.assign.len() {
                                s.params.assign.remove(k);
                            }
                        })),
                )
        }))
        .child(row().flex_wrap().children(presets.map(|(key, value)| {
            Button::new(format!("attr-{key}"), format!("+ {key}"))
                .variant(ButtonVariant::Ghost)
                .on_click(click(this, id, move |s| {
                    s.params.assign.retain(|a| a.key != key);
                    s.params.assign.push(Attribute {
                        key: key.into(),
                        value: value.into(),
                    });
                }))
        })))
}
