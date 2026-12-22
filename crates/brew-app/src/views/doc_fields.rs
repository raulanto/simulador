//! Campos que se editan en el lugar (Intro o salir guarda, Esc deshace) sobre un bloque de
//! configuración del proyecto (`Doc`): cada cambio va al dominio con deshacer.

use ely_gpui_component::{
    buttons::IconButton,
    forms::{Choice, InlineEdit, Select, Switch},
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;
use crate::app::doc_edit::Doc;
use crate::views::format;

fn labeled(id: String, label: &str, help: &str, field: AnyElement) -> AnyElement {
    let el = div()
        .id(format!("{id}-campo"))
        .flex()
        .flex_col()
        .gap_1()
        .min_w(px(110.0))
        .child(div().text_xs().child(label.to_string()))
        .child(field);
    if help.is_empty() {
        el.into_any_element()
    } else {
        el.tooltip(Tooltip::text(help.to_string()))
            .into_any_element()
    }
}

/// Un número con su unidad.
pub fn num<T: Doc>(
    id: String,
    label: &str,
    unit: &str,
    help: &str,
    v: f64,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut T, f64) + 'static,
) -> AnyElement {
    let this = this.clone();
    let edit = InlineEdit::new(id.clone(), format::number(v))
        .label(label.to_string())
        .on_commit(move |t, _, cx| {
            let t = t.to_string();
            this.update(cx, |w, cx| {
                w.doc_number(&t, |m, v| set(m, v));
                cx.notify();
            })
        });
    let field = div()
        .flex()
        .items_center()
        .gap_1()
        .child(div().flex_1().child(edit))
        .children((!unit.is_empty()).then(|| div().text_xs().child(unit.to_string())))
        .into_any_element();
    labeled(id, label, help, field)
}

pub fn text<T: Doc>(
    id: String,
    label: &str,
    v: &str,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut T, String) + 'static,
) -> AnyElement {
    let this = this.clone();
    let edit = InlineEdit::new(id.clone(), v.to_string())
        .label(label.to_string())
        .placeholder("—")
        .on_commit(move |t, _, cx| {
            let t = t.trim().to_string();
            this.update(cx, |w, cx| {
                w.doc_edit(|m| set(m, t));
                cx.notify();
            })
        })
        .into_any_element();
    labeled(id, label, "", edit)
}

pub fn switch<T: Doc>(
    id: String,
    label: &str,
    on: bool,
    can: bool,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut T, bool) + 'static,
) -> AnyElement {
    let this = this.clone();
    Switch::new(id, on)
        .label(label.to_string())
        .disabled(!can)
        .on_change(move |v, _, cx| {
            this.update(cx, |w, cx| {
                w.doc_edit(|m| set(m, v));
                cx.notify();
            })
        })
        .into_any_element()
}

/// Una lista de opciones (clave, texto).
pub fn pick<T: Doc>(
    id: String,
    label: &str,
    choices: Vec<(String, String)>,
    selected: &str,
    can: bool,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut T, String) + 'static,
) -> AnyElement {
    let this = this.clone();
    let empty = choices.is_empty();
    let s = Select::new(
        id.clone(),
        choices
            .into_iter()
            .map(|(k, t)| Choice::new(k, t))
            .collect::<Vec<_>>(),
    )
    .selected(selected.to_string())
    .disabled(!can || empty)
    .on_change(move |v, _, cx| {
        let v = v.to_string();
        this.update(cx, |w, cx| {
            w.doc_edit(|m| set(m, v));
            cx.notify();
        })
    });
    labeled(
        id,
        label,
        "",
        div().min_w(px(150.0)).child(s).into_any_element(),
    )
}

pub fn remove<T: Doc>(
    id: String,
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut T) + 'static,
) -> AnyElement {
    let this = this.clone();
    IconButton::new(id, IconName::X)
        .tooltip("Quitar (se puede deshacer)")
        .on_click(move |_, _, cx| {
            this.update(cx, |w, cx| {
                w.doc_edit(|m| f(m));
                cx.notify();
            })
        })
        .into_any_element()
}

pub fn row(cx: &App) -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .items_end()
        .gap_3()
        .py_2()
        .border_b_1()
        .border_color(cx.theme().colors.border)
}
