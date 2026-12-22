//! Gráfica de la corrida: una variable a la vez, por réplica (barras con la media y la banda del
//! IC 95 % como reglas) o como histograma.

use brew_core::experiment::ExperimentRun;
use ely_gpui_component::{
    buttons::SegmentedControl,
    charts::{BarChart, Histogram, Series},
    primitives::IconName,
};
use gpui::{AnyElement, Entity, IntoElement, ParentElement, Styled, div, px};

use super::num;
use super::results::drawable;
use crate::app::PlantWindow;
use crate::views::rules::menu;

pub(super) fn chart(
    w: &PlantWindow,
    p: &brew_core::Project,
    run: &ExperimentRun,
    this: &Entity<PlantWindow>,
) -> AnyElement {
    let ui = &w.experiments;
    let var = ui
        .chart_var
        .min(run.experiment.responses.len().saturating_sub(1));
    let Some(k) = run.experiment.responses.get(var) else {
        return div().into_any_element();
    };
    let points: Vec<(usize, f64)> = run
        .values
        .iter()
        .enumerate()
        .filter_map(|(r, v)| v.get(var).copied().flatten().map(|x| (r, x)))
        .filter(|(_, x)| drawable(*x))
        .collect();
    let pick = menu(
        "exp-grafica-var",
        format!("Variable: {}", k.label(p)),
        run.experiment
            .responses
            .iter()
            .enumerate()
            .map(|(i, r)| (i, r.label(p))),
        true,
        this,
        |w, i, _| w.experiments.chart_var = i,
    );
    let toggle = {
        let this = this.clone();
        SegmentedControl::new(
            "exp-grafica-modo",
            if ui.histogram { "hist" } else { "rep" },
        )
        .segment("rep", "Por réplica", Some(IconName::ChartColumn))
        .segment("hist", "Histograma", Some(IconName::ChartBar))
        .on_change(move |v, _, cx| {
            let hist = v.as_ref() == "hist";
            this.update(cx, |w, cx| {
                w.experiments.histogram = hist;
                cx.notify();
            });
        })
    };
    let s = run.summary.get(var);
    let id = format!("exp-grafica-{}-{var}", run.id);
    let body: AnyElement = if points.len() < 2 {
        div()
            .text_sm()
            .child("Hacen falta al menos dos réplicas con valor para la gráfica.")
            .into_any_element()
    } else if ui.histogram {
        let values = points.iter().map(|(_, x)| *x);
        let spread = points.iter().any(|(_, x)| *x != points[0].1);
        if spread {
            Histogram::new(id, values)
                .bins(points.len().clamp(3, 12))
                .w_full()
                .h(px(220.0))
                .into_any_element()
        } else {
            div()
                .text_sm()
                .child("Todas las réplicas dieron lo mismo: no hay reparto que mostrar.")
                .into_any_element()
        }
    } else {
        let labels = points.iter().map(|(r, _)| format!("{}", r + 1));
        let mut c = BarChart::new(id, labels)
            .series(Series::new(k.label(p), points.iter().map(|(_, x)| *x)));
        if let Some(s) = s.filter(|s| drawable(s.mean)) {
            c = c.rule(s.mean, "Media");
            if s.n >= 2 && drawable(s.half_width) {
                c = c
                    .rule(s.mean - s.half_width, "IC 95 % −")
                    .rule(s.mean + s.half_width, "IC 95 % +");
            }
        }
        c.format(num).w_full().h(px(220.0)).into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(pick)
                .child(toggle),
        )
        .child(body)
        .into_any_element()
}
