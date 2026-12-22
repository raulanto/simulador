//! Pestaña «Fórmulas» (ADR 0010): KPIs propios, variables con su valor en vivo, el editor de
//! la variable elegida y el catálogo de funciones, variables y datos de la planta.

mod catalog;
pub mod editor;
pub mod highlight;

use brew_core::formula::{Value, usage};
use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    feedback::EmptyState,
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use crate::app::PlantWindow;
use crate::views::{act_cx, form, format};

/// Un valor como se muestra: número con coma y unidad, VERDADERO/FALSO o el código de error.
pub fn shown(v: &Value, unit: &str) -> String {
    match v {
        Value::Num(n) => format::value(*n, unit),
        Value::List(l) => format!("{} valores", l.len()),
        other => other.display(),
    }
}

/// El motivo de un valor con error, para el tooltip.
pub fn why(v: &Value) -> Option<String> {
    v.error().map(ToString::to_string)
}

fn kpis(plant: &Plant, cx: &App) -> Option<AnyElement> {
    let list: Vec<_> = plant
        .project
        .formulas
        .variables
        .iter()
        .filter(|f| f.kpi)
        .collect();
    if list.is_empty() {
        return None;
    }
    Some(
        form::section(
            "KPIs del proyecto",
            "Variables marcadas como KPI, con la planta como está ahora.",
            cx,
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_3()
                .children(list.into_iter().map(|f| {
                    let v = plant.evaluate(&f.name);
                    crate::views::statistics::tile(
                        format!("fx-kpi-{}", f.id),
                        &f.name,
                        shown(&v, &f.unit),
                        why(&v).unwrap_or_else(|| format::short(&f.expr, 40)),
                        if f.description.is_empty() {
                            &f.expr
                        } else {
                            &f.description
                        },
                        cx,
                    )
                })),
        )
        .into_any_element(),
    )
}

fn variables(w: &PlantWindow, plant: &Plant, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let list = &plant.project.formulas.variables;
    if list.is_empty() {
        return EmptyState::new(
            "fx-vacio",
            IconName::SquareFunction,
            "Sin variables todavía",
        )
        .body(
            "Una variable es una fórmula con nombre, como «sobrecalentamiento = \
                 TAG(\"TT-101\")-65». Úsala por su nombre en otras fórmulas, en las hojas, en \
                 condiciones de etapa y en experimentos.",
        )
        .into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .children(list.iter().map(|f| {
            let v = plant.evaluate(&f.name);
            let id = f.id.clone();
            let on = w.formulas.editing.as_ref() == Some(&f.id) && w.formulas.open;
            let users = usage(&plant.project, &f.name).len();
            div()
                .id(format!("fx-fila-{}", f.id))
                .flex()
                .items_center()
                .gap_3()
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .when(on, |d| d.bg(colors.active))
                .hover(|s| s.bg(colors.hover))
                .on_click(act_cx(this, move |w, cx| w.formula_pick(id.clone(), cx)))
                .child(
                    div()
                        .w(px(180.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(f.name.clone()),
                )
                .child(
                    div()
                        .id(format!("fx-valor-{}", f.id))
                        .w(px(140.0))
                        .text_color(if v.error().is_some() {
                            colors.danger
                        } else {
                            colors.fg
                        })
                        .tooltip(Tooltip::text(
                            why(&v).unwrap_or_else(|| "Valor con la planta como está".into()),
                        ))
                        .child(shown(&v, &f.unit)),
                )
                .child(
                    div()
                        .flex_1()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child(format::short(&f.expr, 70)),
                )
                .children(f.kpi.then(|| Badge::new("KPI").tone(Tone::Info)))
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child(match users {
                            0 => "sin usos".to_string(),
                            1 => "1 uso".to_string(),
                            n => format!("{n} usos"),
                        }),
                )
        }))
        .into_any_element()
}

pub fn formulas_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::EditRules);
    let mut body: Vec<AnyElement> = Vec::new();
    body.extend(kpis(plant, cx));
    body.push(
        form::section(
            "Variables",
            "Elige una para editarla. El valor se recalcula con la simulación.",
            cx,
        )
        .child(variables(w, plant, this, cx))
        .into_any_element(),
    );
    if w.formulas.open {
        body.push(editor::editor(w, plant, can, this, cx));
    }
    body.push(catalog::catalog(w, plant, this, cx));
    form::page(
        "doc-formulas",
        "Fórmulas".into(),
        "Variables con nombre, KPIs propios y catálogo de funciones",
        vec![
            Button::new("fx-nueva", "Nueva variable")
                .icon(IconName::Plus)
                .variant(ButtonVariant::Secondary)
                .disabled(!can)
                .on_click(act_cx(this, |w, cx| w.formula_new(cx)))
                .into_any_element(),
        ],
        body,
        cx,
    )
}
