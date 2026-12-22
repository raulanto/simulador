//! Gráfica de la categoría: estado de cada equipo apilado en el tiempo (Recursos), tendencia de
//! entidades y cola (Entidades, Colas), tiempo por paso (Procesos) y nivel de cada material.

use brew_core::Plant;
use brew_core::equipment::EquipmentState;
use brew_core::stats::{Category, Report};
use ely_gpui_component::charts::{BarChart, LineChart, Series};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::form;

fn finite(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(-1e30, 1e30)
    } else {
        0.0
    }
}

fn empty(text: &'static str) -> AnyElement {
    div().text_sm().child(text).into_any_element()
}

/// Barras horizontales apiladas: % del tiempo en cada estado por equipo.
fn states(plant: &Plant) -> AnyElement {
    let rows: Vec<_> = plant
        .project
        .equipment
        .iter()
        .filter_map(|e| {
            plant
                .stats()
                .equipment
                .get(&e.id)
                .map(|s| (e.tag.clone(), s))
        })
        .filter(|(_, s)| s.total_s() > 0.0)
        .collect();
    if rows.is_empty() {
        return empty("Sin tiempo medido todavía.");
    }
    let mut chart = BarChart::new("est-estados", rows.iter().map(|(t, _)| t.clone()))
        .stacked()
        .horizontal()
        .format(|v| format!("{v:.0} %"));
    for st in EquipmentState::ALL {
        chart = chart.series(Series::new(
            st.label(),
            rows.iter().map(|(_, s)| finite(100.0 * s.share(st))),
        ));
    }
    div()
        .h(px((rows.len() as f32 * 26.0).max(120.0)))
        .child(chart)
        .into_any_element()
}

fn flow(w: &PlantWindow) -> AnyElement {
    let f = &w.sim.flow;
    if f.len() < 2 {
        return empty("Corre una secuencia para ver la tendencia de entidades y cola.");
    }
    let n = f.len();
    let labels = (0..n).map(|i| format!("{}", i as i64 + 1 - n as i64));
    let chart = LineChart::new("est-tendencia", labels)
        .series(Series::new("En el sistema", f.iter().map(|x| finite(x.0))))
        .series(Series::new("En cola", f.iter().map(|x| finite(x.1))));
    div().h(px(200.0)).child(chart).into_any_element()
}

/// Barras con una medida por sujeto de la categoría.
fn bars(r: &Report, c: Category, suffix: &str, name: &str, id: &'static str) -> AnyElement {
    let rows: Vec<_> = r.of(c).filter(|x| x.key.ends_with(suffix)).collect();
    if rows.is_empty() {
        return empty("Nada que graficar en esta categoría.");
    }
    let chart = BarChart::new(id, rows.iter().map(|x| x.subject.clone())).series(Series::new(
        name.to_string(),
        rows.iter().map(|x| finite(x.value)),
    ));
    div().h(px(200.0)).child(chart).into_any_element()
}

pub(super) fn chart(
    w: &PlantWindow,
    plant: &Plant,
    r: &Report,
    c: Category,
    cx: &App,
) -> AnyElement {
    let (title, help, body) = match c {
        Category::Resources => (
            "Estado de los equipos",
            "Parte del tiempo encendido, apagado, esperando autorización, en falla o bloqueado.",
            states(plant),
        ),
        Category::Entities | Category::Queues => (
            "Entidades y cola",
            "Ventana visible de la simulación, un punto por paso.",
            flow(w),
        ),
        Category::Processes => (
            "Tiempo por paso",
            "Promedio por entidad, sin la espera en cola.",
            bars(r, c, "/proceso", "Tiempo en el paso (s)", "est-pasos"),
        ),
        Category::Inventory => (
            "Nivel promedio",
            "Disponible ponderado por tiempo, en la unidad de cada material.",
            bars(r, c, "/nivel", "Nivel promedio", "est-inventario"),
        ),
    };
    form::section(title, help, cx)
        .child(body)
        .into_any_element()
}
