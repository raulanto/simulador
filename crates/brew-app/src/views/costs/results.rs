//! Resultados: qué se costea, tarjetas (total, por litro, ociosidad, VA y NVA), cascada del
//! desglose, tabla por línea y lo que no se pudo calcular.

use brew_core::Plant;
use brew_core::cost::{Concept, CostReport};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    charts::WaterfallChart,
    feedback::EmptyState,
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::app::costs::Scope;
use crate::views::statistics::tile;
use crate::views::{act, form};

fn scope_bar(w: &PlantWindow, plant: &Plant, this: &Entity<PlantWindow>) -> AnyElement {
    let pick = |id: String, label: String, scope: Scope| {
        let on = w.costs.scope == scope;
        Button::new(id, label)
            .variant(if on {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .on_click(act(this, move |w| w.costs.scope = scope.clone()))
    };
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .child(pick("cos-corrida".into(), "Corrida".into(), Scope::Run))
        .child(pick(
            "cos-lote".into(),
            "Lote abierto o último".into(),
            Scope::Batch(None),
        ))
        .children(plant.project.batches.iter().rev().take(6).map(|b| {
            pick(
                format!("cos-lote-{}", b.id),
                b.code.clone(),
                Scope::Batch(Some(b.id.clone())),
            )
        }))
        .into_any_element()
}

fn tiles(r: &CostReport, cx: &App) -> AnyElement {
    let money = |v| r.currency.format(v);
    let what = if r.batches == 1 {
        format!("{} · {:.2} h", r.scope, r.hours)
    } else {
        format!("{} · {:.2} h · {} lotes", r.scope, r.hours, r.batches)
    };
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(tile("cos-t-total", "Costo total", money(r.total()), what, "Suma de todas las líneas del desglose.", cx))
        .child(tile(
            "cos-t-litro",
            "Costo por litro",
            r.per_liter().map_or("—".into(), money),
            format!("{:.1} L", r.liters),
            "Total entre los litros medidos en el tanque de servicio, o los esperados de la receta si aún no hay medida.",
            cx,
        ))
        .child(tile(
            "cos-t-botella",
            "Costo por botella",
            r.per_bottle().map_or("—".into(), money),
            match r.per_case() {
                Some(c) => format!("{} botellas · {} por caja", r.bottles, money(c)),
                None => format!("{} botellas", r.bottles),
            },
            "Total entre las botellas buenas que entraron como producto terminado (línea de envasado, ADR 0013).",
            cx,
        ))
        .child(tile(
            "cos-t-ocio",
            "Ociosidad",
            crate::views::format::percent(r.idle_pct()),
            money(r.of(Concept::ResourceIdle)),
            "Parte del total que pagan los recursos sin usar.",
            cx,
        ))
        .child(tile(
            "cos-t-va",
            "Valor agregado / sin valor",
            format!("{} / {}", money(r.value_added), money(r.non_value_added)),
            "tiempo de entidades".into(),
            "Costo por hora de entidad repartido por la clase de tiempo de cada paso (fase B).",
            cx,
        ))
        .into_any_element()
}

fn waterfall(r: &CostReport) -> AnyElement {
    let parts = r.by_concept();
    if parts.is_empty() {
        return EmptyState::new("cos-vacio", IconName::DollarSign, "Todavía no hay costos")
            .body(
                "Escribe tarifas abajo y corre la simulación o un lote: el desglose aparece aquí.",
            )
            .into_any_element();
    }
    parts
        .into_iter()
        .fold(WaterfallChart::new("cos-cascada"), |c, (k, v)| {
            c.step(k.label(), v)
        })
        .total("Total")
        .w_full()
        .h(px(240.0))
        .into_any_element()
}

fn table(r: &CostReport, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let money = |v| r.currency.format(v);
    let total = r.total();
    let mut lines = r.lines.clone();
    lines.sort_by(|a, b| {
        a.concept
            .cmp(&b.concept)
            .then(b.amount.total_cmp(&a.amount))
    });
    let cell = |t: String, w: f32| div().w(px(w)).text_sm().child(t);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .gap_2()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(cell("Concepto".into(), 160.0))
                .child(cell("Qué".into(), 180.0))
                .child(cell("Monto".into(), 140.0))
                .child(cell("%".into(), 60.0))
                .child(div().flex_1().child("Cómo salió")),
        )
        .children(lines.into_iter().map(|l| {
            let pct = if total > 0.0 {
                100.0 * l.amount / total
            } else {
                0.0
            };
            div()
                .flex()
                .gap_2()
                .py_1()
                .border_b_1()
                .border_color(colors.border)
                .child(cell(l.concept.label().into(), 160.0))
                .child(cell(l.subject, 180.0))
                .child(cell(money(l.amount), 140.0))
                .child(cell(format!("{pct:.1}"), 60.0))
                .child(
                    div()
                        .flex_1()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child(l.detail),
                )
        }))
        .into_any_element()
}

pub(super) fn results(
    w: &PlantWindow,
    plant: &Plant,
    r: Option<&CostReport>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let mut s = form::section(
        "Resultados",
        "Se recalculan con la simulación. La corrida cuenta desde el arranque o el último reinicio de estadísticas.",
        cx,
    )
    .child(scope_bar(w, plant, this));
    let Some(r) = r else {
        return s
            .child(div().text_sm().child("No hay lotes de producción todavía."))
            .into_any_element();
    };
    s = s.child(tiles(r, cx)).child(waterfall(r));
    if !r.problems.is_empty() {
        s = s.child(
            div()
                .flex()
                .flex_col()
                .text_xs()
                .text_color(colors.warning)
                .children(
                    r.problems
                        .iter()
                        .map(|p| div().child(format!("Aviso: {p}"))),
                ),
        );
    }
    s.child(table(r, cx)).into_any_element()
}
