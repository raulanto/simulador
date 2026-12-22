//! Campos de la configuración de costos: se editan en el lugar (clic, escribir, Intro o salir
//! guarda; Esc deshace) y cada cambio va al dominio con deshacer. Una tarifa acepta un número o
//! una fórmula con «=»; si es fórmula, se ve su valor de ahora.

use brew_core::Plant;
use brew_core::cost::{CostSettings, Rate};
use ely_gpui_component::{
    buttons::IconButton,
    forms::InlineEdit,
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;

/// Una tarifa con su etiqueta, unidad, ayuda y, si es fórmula, su valor.
#[allow(clippy::too_many_arguments)]
pub fn rate(
    id: String,
    label: &str,
    unit: &str,
    help: &str,
    r: &Rate,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut CostSettings, Rate) + 'static,
) -> AnyElement {
    let this = this.clone();
    let value = match r {
        Rate::Formula(f) => Some(match plant.evaluate(f).as_num() {
            Ok(v) => format!("= {}", crate::views::format::number(v)),
            Err(e) => e.to_string(),
        }),
        Rate::Value(_) => None,
    };
    div()
        .id(format!("{id}-campo"))
        .flex()
        .flex_col()
        .gap_1()
        .min_w(px(160.0))
        .tooltip(Tooltip::text(format!(
            "{help} Número o fórmula con «=», por ejemplo =TARIFA(\"energia\")*1,16."
        )))
        .child(div().text_xs().child(label.to_string()))
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    div().flex_1().child(
                        InlineEdit::new(id, r.text())
                            .label(label.to_string())
                            .placeholder("0")
                            .on_commit(move |text, _, cx| {
                                let text = text.to_string();
                                this.update(cx, |w, cx| {
                                    w.cost_rate(&text, |c, r| set(c, r));
                                    cx.notify();
                                })
                            }),
                    ),
                )
                .children((!unit.is_empty()).then(|| div().text_xs().child(unit.to_string()))),
        )
        .children(value.map(|v| div().text_xs().child(v)))
        .into_any_element()
}

/// Un texto (nombre, unidad, moneda).
pub fn text(
    id: String,
    label: &str,
    value: &str,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut CostSettings, String) + 'static,
) -> AnyElement {
    let this = this.clone();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .min_w(px(140.0))
        .child(div().text_xs().child(label.to_string()))
        .child(
            InlineEdit::new(id, value.to_string())
                .label(label.to_string())
                .placeholder("—")
                .on_commit(move |text, _, cx| {
                    let text = text.trim().to_string();
                    this.update(cx, |w, cx| {
                        w.cost_edit(|c| set(c, text));
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

/// Botón para quitar una fila de una lista.
pub fn remove(
    id: String,
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut CostSettings) + 'static,
) -> AnyElement {
    let this = this.clone();
    IconButton::new(id, IconName::X)
        .tooltip("Quitar (se puede deshacer)")
        .on_click(move |_, _, cx| {
            this.update(cx, |w, cx| {
                w.cost_edit(|c| f(c));
                cx.notify();
            })
        })
        .into_any_element()
}

/// Fila de campos que se acomoda al ancho.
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
