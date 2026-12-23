//! Pestaña «Estadísticas» (ADR 0008): el reporte de la corrida interactiva al estilo de Arena.
//! Tarjetas con lo principal, categorías (Entidades, Recursos, Colas, Procesos, Inventario) en
//! un control segmentado, la tabla de la categoría y su gráfica (`charts.rs`). Se actualiza en
//! vivo con la simulación.

mod charts;
pub(crate) mod words;

use brew_core::Plant;
use brew_core::stats::{Category, Report, report};
use ely_gpui_component::{
    buttons::SegmentedControl,
    feedback::EmptyState,
    primitives::{IconName, Tooltip},
    tables::Table,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;
use crate::views::{form, format};

/// Una tarjeta de cifra: etiqueta, valor ya formateado, contexto y ayuda al pasar el mouse.
/// shortcut: propia y no `KpiCard` porque el número animado de Ely sale con punto decimal.
pub(crate) fn tile(
    id: impl Into<gpui::ElementId>,
    label: &str,
    value: String,
    caption: String,
    help: &str,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    div()
        .id(id)
        .flex_1()
        .min_w(px(170.0))
        .max_w(px(320.0))
        .p_3()
        .flex()
        .flex_col()
        .gap_1()
        .rounded_md()
        .border_1()
        .border_color(colors.border)
        .tooltip(Tooltip::text(help.to_string()))
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .text_2xl()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(value),
        )
        .child(div().text_xs().text_color(colors.fg_muted).child(caption))
        .into_any_element()
}

/// Lo principal en tarjetas: tiempo medido, salidas, WIP y la utilización más alta.
fn kpis(plant: &Plant, r: &Report, cx: &App) -> impl IntoElement {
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
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(tile(
            "est-medido",
            "Tiempo medido",
            format::duration(r.time_s),
            "Desde el inicio o el fin del calentamiento".into(),
            "Tiempo simulado sobre el que se calculan los promedios.",
            cx,
        ))
        .child(tile(
            "est-salidas",
            "Entidades que salieron",
            format::number(sum("/salidas")),
            format::value(sum("/por_hora"), "1/h"),
            "Entidades que terminaron por un Dispose (throughput por hora abajo).",
            cx,
        ))
        .child(tile(
            "est-wip",
            "En proceso (WIP)",
            format::number(r.value("ent/sistema/wip").unwrap_or(0.0)),
            format!(
                "Máximo {}",
                format::number(r.value("ent/sistema/wip_max").unwrap_or(0.0))
            ),
            "Entidades dentro del sistema, promedio en el tiempo (WIP, trabajo en proceso).",
            cx,
        ))
        .child(tile(
            "est-uso",
            "Recurso más ocupado",
            format::percent(busiest.map_or(0.0, |x| x.value)),
            busiest.map_or("—".into(), |x| words::subject(&plant.project, x)),
            "Utilización más alta entre equipos y pasos Process.",
            cx,
        ))
}

fn table(plant: &Plant, r: &Report, c: Category) -> AnyElement {
    r.of(c)
        .enumerate()
        .fold(
            Table::new(vec!["Sujeto", "Medida", "Valor"]),
            |t, (i, x)| {
                t.row([
                    div()
                        .child(words::subject(&plant.project, x))
                        .into_any_element(),
                    div()
                        .id(("est-medida", i))
                        .tooltip(Tooltip::text(words::tip(x)))
                        .child(x.metric)
                        .into_any_element(),
                    div()
                        .child(format::value(x.value, x.unit))
                        .into_any_element(),
                ])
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
    // Las categorías de un módulo apagado no se ofrecen (ADR 0016).
    let shown = |c: &&Category| {
        brew_core::modules::owner_of_category(**c).is_none_or(|m| plant.project.module_on(m))
    };
    let tab = if shown(&&tab) {
        tab
    } else {
        Category::ALL
            .iter()
            .find(|c| shown(c))
            .copied()
            .unwrap_or(tab)
    };
    let segments = {
        let this = this.clone();
        Category::ALL
            .iter()
            .filter(shown)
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
    let mut body: Vec<AnyElement> = vec![kpis(plant, &r, cx).into_any_element()];
    body.push(segments.into_any_element());
    if r.of(tab).next().is_none() {
        body.push(
            EmptyState::new("est-categoria-vacia", IconName::ChartColumn, tab.label())
                .body(words::empty(tab))
                .into_any_element(),
        );
    } else {
        body.push(charts::chart(w, plant, &r, tab, cx));
        body.push(
            form::section(
                tab.label(),
                "Valores medidos. Pasa el mouse sobre una medida para ver qué es y su clave, \
                 que sirve en Experimentos › «+ Estadística».",
                cx,
            )
            .child(table(plant, &r, tab))
            .into_any_element(),
        );
    }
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
    if let Some(n) =
        crate::views::guide::notice(w, plant, crate::app::store_form::Sheet::Statistics, this)
    {
        body.insert(0, n);
    }
    form::page(
        "doc-estadisticas",
        "Estadísticas".into(),
        "Cómo se comporta la corrida en curso: entidades, recursos, colas, pasos e inventario, al estilo del reporte de Arena",
        Vec::new(),
        body,
        cx,
    )
}
