//! Comparar escenarios: se fija lo que se ve como A, se cambia algo (tarifas, receta, equipos) y
//! lo de ahora es B. Con la inversión y los lotes por mes sale el ahorro, la recuperación y el
//! ROI a un año.

use brew_core::cost::{Concept, CostReport, Roi};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    charts::{BarChart, Series},
    forms::InlineEdit,
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::app::costs::per_batch;
use crate::views::statistics::tile;
use crate::views::{act, form, format};

fn number(
    id: &'static str,
    label: &str,
    v: f64,
    this: &Entity<PlantWindow>,
    set: fn(&mut PlantWindow, f64),
) -> AnyElement {
    let this = this.clone();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .min_w(px(160.0))
        .child(div().text_xs().child(label.to_string()))
        .child(
            InlineEdit::new(id, format::number(v))
                .label(label.to_string())
                .on_commit(move |t, _, cx| {
                    let v: f64 = t.replace(',', ".").trim().parse().unwrap_or(f64::NAN);
                    this.update(cx, |w, cx| {
                        if v.is_finite() && v >= 0.0 {
                            set(w, v);
                        } else {
                            w.status = Some(format!("«{t}» no es un número válido"));
                        }
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

pub(super) fn scenarios(
    w: &PlantWindow,
    now: Option<&CostReport>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let mut s = form::section(
        "Comparar escenarios",
        "Fija lo de ahora como A, cambia algo y compara con B (lo que se ve). El historial también guarda el costo de cada corrida.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap_3()
            .child(
                Button::new("cos-fijar", "Fijar como escenario A")
                    .icon(IconName::Pin)
                    .variant(ButtonVariant::Secondary)
                    .disabled(now.is_none())
                    .on_click(act(this, |w| w.cost_pin())),
            )
            .children(w.costs.scenario_a.is_some().then(|| {
                Button::new("cos-soltar", "Quitar A")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(this, |w| w.costs.scenario_a = None))
            }))
            .child(number("cos-inversion", "Inversión inicial", w.costs.investment, this, |w, v| w.costs.investment = v))
            .child(number("cos-lotes-mes", "Lotes por mes", w.costs.batches_per_month, this, |w, v| w.costs.batches_per_month = v)),
    );
    let (Some(a), Some(b)) = (&w.costs.scenario_a, now) else {
        return s
            .child(div().text_sm().child("Sin escenario A todavía."))
            .into_any_element();
    };
    let roi = Roi::new(
        w.costs.investment,
        per_batch(a),
        per_batch(b),
        w.costs.batches_per_month,
    );
    let money = |v| b.currency.format(v);
    s = s.child(
        div()
            .flex()
            .flex_wrap()
            .gap_3()
            .child(tile(
                "cos-r-lote",
                "Ahorro por lote",
                money(roi.saving_per_batch),
                format!("A {} · B {}", money(per_batch(a)), money(per_batch(b))),
                "Costo de un lote en A menos en B; en una corrida, el total entre sus lotes.",
                cx,
            ))
            .child(tile(
                "cos-r-mes",
                "Ahorro por mes",
                money(roi.saving_per_month),
                format!("{} lotes", format::number(w.costs.batches_per_month)),
                "Ahorro por lote por los lotes del mes.",
                cx,
            ))
            .child(tile(
                "cos-r-recupera",
                "Recuperación",
                roi.payback_months.map_or("No se recupera".into(), |m| {
                    format!("{} meses", format::number(m))
                }),
                roi.payback_batches.map_or(String::new(), |n| {
                    format!("{} lotes", format::number(n.ceil()))
                }),
                "Inversión entre el ahorro.",
                cx,
            ))
            .child(tile(
                "cos-r-roi",
                "ROI a un año",
                roi.roi_year_pct.map_or("—".into(), format::percent),
                "(ahorro de 12 meses − inversión) / inversión".into(),
                "Sin inversión no hay ROI que calcular.",
                cx,
            )),
    );
    let concepts: Vec<Concept> = Concept::ALL
        .into_iter()
        .filter(|c| a.of(*c) != 0.0 || b.of(*c) != 0.0)
        .collect();
    if !concepts.is_empty() {
        let chart = BarChart::new("cos-ab", concepts.iter().map(|c| c.label()))
            .series(Series::new("A", concepts.iter().map(|c| a.of(*c))))
            .series(Series::new("B", concepts.iter().map(|c| b.of(*c))))
            .format({
                let cur = b.currency.clone();
                move |v| cur.format(v)
            })
            .w_full()
            .h(px(220.0));
        s = s.child(chart);
    }
    s.into_any_element()
}
