//! Pestaña «Estadísticas» (ADR 0008): el reporte de la corrida interactiva al estilo de Arena.
//! Tarjetas con lo principal, categorías (Entidades, Recursos, Colas, Procesos, Inventario) en
//! un control segmentado, la tabla de la categoría y su gráfica (`charts.rs`). Se actualiza en
//! vivo con la simulación.

mod charts;
mod side;

pub use side::statistics_side;

use brew_core::Plant;
use brew_core::stats::{Category, Report, report};
use ely_gpui_component::{
    buttons::SegmentedControl,
    data_display::{KpiCard, Statistic},
    feedback::EmptyState,
    primitives::IconName,
    tables::Table,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::form;

/// Cifra corta para la tabla.
fn num(v: f64) -> String {
    if v.abs() >= 100.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.3}")
    }
}

/// Lo principal en tarjetas: tiempo medido, salidas, WIP y la utilización más alta.
fn kpis(r: &Report) -> impl IntoElement {
    let sum = |suffix: &str| -> f64 {
        r.of(Category::Entities)
            .filter(|x| x.key.ends_with(suffix) && !x.key.starts_with("ent/sistema/"))
            .map(|x| x.value)
            .sum()
    };
    let busiest = r
        .of(Category::Resources)
        .filter(|x| x.key.ends_with("/uso"))
        .max_by(|a, b| a.value.total_cmp(&b.value));
    let card =
        |id: &'static str, label: String, v: f64, d: usize, suffix: &'static str, cap: String| {
            KpiCard::new(Statistic::new(id, label, v).decimals(d).suffix(suffix)).caption(cap)
        };
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(card(
            "est-medido",
            "Tiempo medido".into(),
            r.time_s / 60.0,
            1,
            " min",
            "desde el inicio o el calentamiento".into(),
        ))
        .child(card(
            "est-salidas",
            "Entidades que salieron".into(),
            sum("/salidas"),
            0,
            "",
            format!("{:.1} por hora", sum("/por_hora")),
        ))
        .child(card(
            "est-wip",
            "En proceso (WIP)".into(),
            r.value("ent/sistema/wip").unwrap_or(0.0),
            2,
            "",
            format!("máx. {:.0}", r.value("ent/sistema/wip_max").unwrap_or(0.0)),
        ))
        .child(card(
            "est-uso",
            "Recurso más ocupado".into(),
            busiest.map_or(0.0, |x| x.value),
            1,
            " %",
            busiest.map_or("—".into(), |x| x.subject.clone()),
        ))
}

fn table(r: &Report, c: Category) -> AnyElement {
    r.of(c)
        .fold(
            Table::new(vec!["Sujeto", "Medida", "Valor", "Unidad", "Clave"]),
            |t, x| {
                t.row(
                    [
                        x.subject.clone(),
                        x.metric.to_string(),
                        num(x.value),
                        x.unit.to_string(),
                        x.key.clone(),
                    ]
                    .into_iter()
                    .map(|s| div().child(s)),
                )
            },
        )
        .into_any_element()
}

pub fn statistics_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let muted = cx.theme().colors.fg_muted;
    let r = report(plant, None);
    let tab = Category::ALL[w.stats_tab.min(Category::ALL.len() - 1)];
    let segments = {
        let this = this.clone();
        Category::ALL
            .iter()
            .enumerate()
            .fold(
                SegmentedControl::new("est-categoria", tab.label()),
                |s, (_, c)| s.segment(c.label(), c.label(), None),
            )
            .on_change(move |v, _, cx| {
                let i = Category::ALL.iter().position(|c| c.label() == v.as_ref());
                this.update(cx, |w, cx| {
                    w.stats_tab = i.unwrap_or(0);
                    cx.notify();
                });
            })
    };
    let mut body: Vec<AnyElement> = vec![kpis(&r).into_any_element()];
    if r.time_s <= 0.0 {
        body.push(
            EmptyState::new("est-vacio", IconName::ChartColumn, "Aún no hay nada medido")
                .body(
                    "Inicia la simulación o una secuencia: aquí aparecen el tiempo de las \
                     entidades, la utilización de cada recurso, las colas, los pasos y el \
                     inventario. Los experimentos usan estas mismas cifras como variables.",
                )
                .into_any_element(),
        );
    }
    body.push(segments.into_any_element());
    body.push(charts::chart(w, plant, &r, tab, cx));
    body.push(
        form::section(
            tab.label(),
            "Valores medidos; la clave sirve en «+ Estadística».",
            cx,
        )
        .child(table(&r, tab))
        .into_any_element(),
    );
    body.push(
        div()
            .text_xs()
            .text_color(muted)
            .child(
                "Promedios ponderados por tiempo para colas, WIP, uso y niveles; por entidad \
                 para tiempos. Un reinicio de la simulación borra lo medido.",
            )
            .into_any_element(),
    );
    form::page(
        "doc-estadisticas",
        "Estadísticas".into(),
        "Reporte de la corrida estilo Arena",
        Vec::new(),
        body,
        cx,
    )
}
