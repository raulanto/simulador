//! Gráfica de la categoría: estado de cada equipo apilado (Recursos), tendencia de entidades y
//! cola (Entidades, Colas), tiempo por paso (Procesos) y nivel de cada material. Las cifras
//! salen con `format` (coma decimal, tiempos legibles); Ely pone la leyenda solo con más de una
//! serie y el tooltip con nombre y valor.

use brew_core::Plant;
use brew_core::equipment::EquipmentState;
use brew_core::stats::{Category, Report};
use ely_gpui_component::charts::{BarChart, LineChart, Series};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};

use super::words;
use crate::app::PlantWindow;
use crate::views::{form, format};

/// Largo máximo de un nombre al borde de la gráfica; el completo está en la tabla.
const LABEL: usize = 24;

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

/// Barras horizontales apiladas: % del tiempo en cada estado por equipo, el más ocupado arriba.
/// Las series van siempre en el orden de `EquipmentState::ALL` para que cada estado tenga el
/// mismo color en cualquier proyecto.
fn states(plant: &Plant) -> AnyElement {
    let p = &plant.project;
    let mut rows: Vec<_> = p
        .equipment
        .iter()
        .filter_map(|e| plant.stats().equipment.get(&e.id).map(|s| (e, s)))
        .filter(|(_, s)| s.total_s() > 0.0)
        .collect();
    if rows.is_empty() {
        return empty("Sin tiempo medido todavía: inicia la simulación.");
    }
    rows.sort_by(|a, b| {
        b.1.share(EquipmentState::On)
            .total_cmp(&a.1.share(EquipmentState::On))
    });
    let names = rows
        .iter()
        .map(|(e, _)| format::short(&words::named(p, &e.tag), LABEL));
    let mut chart = BarChart::new("est-estados", names)
        .stacked()
        .horizontal()
        .format(format::percent);
    for st in EquipmentState::ALL {
        chart = chart.series(Series::new(
            st.label(),
            rows.iter().map(|(_, s)| finite(100.0 * s.share(st))),
        ));
    }
    div()
        .h(px((rows.len() as f32 * 28.0 + 60.0).clamp(160.0, 520.0)))
        .child(chart)
        .into_any_element()
}

fn flow(w: &PlantWindow) -> AnyElement {
    let f = &w.sim.flow;
    if f.len() < 2 {
        return empty("Corre una secuencia para ver la tendencia de entidades y cola.");
    }
    let n = f.len();
    let dt = w.sim.dt_s.max(1e-9);
    let labels = (0..n).map(|i| match n - 1 - i {
        0 => "ahora".to_string(),
        back => format!("−{}", format::duration(back as f64 * dt)),
    });
    let mean = f.iter().map(|x| finite(x.0)).sum::<f64>() / n as f64;
    let chart = LineChart::new("est-tendencia", labels)
        .series(Series::new("En el sistema", f.iter().map(|x| finite(x.0))))
        .series(Series::new("En cola", f.iter().map(|x| finite(x.1))))
        .rule(
            mean,
            format!("Media en el sistema: {}", format::number(mean)),
        )
        .format(format::number)
        .smooth();
    div().h(px(240.0)).child(chart).into_any_element()
}

/// Barras con una medida por sujeto de la categoría, de mayor a menor.
fn bars(
    plant: &Plant,
    r: &Report,
    c: Category,
    suffix: &str,
    name: &str,
    id: &'static str,
    show: fn(f64) -> String,
) -> AnyElement {
    let mut rows: Vec<_> = r.of(c).filter(|x| x.key.ends_with(suffix)).collect();
    if rows.is_empty() {
        return empty("Nada que graficar en esta categoría.");
    }
    rows.sort_by(|a, b| b.value.total_cmp(&a.value));
    let labels = rows.iter().map(|x| {
        let s = words::subject(&plant.project, x);
        let s = if x.unit.is_empty() || x.unit == "s" {
            s
        } else {
            format!("{s} ({})", x.unit)
        };
        format::short(&s, LABEL)
    });
    let chart = BarChart::new(id, labels)
        .series(Series::new(
            name.to_string(),
            rows.iter().map(|x| finite(x.value).max(0.0)),
        ))
        .format(show);
    div().h(px(240.0)).child(chart).into_any_element()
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
            "Porcentaje del tiempo medido en cada estado: encendido, apagado, esperando \
             autorización, en falla, bloqueado, en mantenimiento o fuera de turno. El más ocupado va arriba; pasa el mouse para \
             leer cada estado.",
            states(plant),
        ),
        Category::Entities | Category::Queues => (
            "Entidades y cola",
            "Cuántas entidades hay en el sistema y cuántas esperan en cola, en los últimos pasos \
             de la simulación (eje horizontal: tiempo hacia atrás). La línea punteada es la media.",
            flow(w),
        ),
        Category::Processes => (
            "Tiempo por paso",
            "Tiempo promedio que cada entidad pasa en el paso, sin contar la cola (process time). \
             De mayor a menor.",
            bars(
                plant,
                r,
                c,
                "/proceso",
                "Tiempo en el paso",
                "est-pasos",
                format::duration,
            ),
        ),
        Category::Oee => (
            "OEE por equipo",
            "Disponibilidad × rendimiento × calidad de cada equipo con fallas, turnos, \
             mantenimiento o ciclo ideal. De mayor a menor; el detalle y el Pareto de paros están \
             en la pestaña «Mantenimiento y turnos».",
            bars(plant, r, c, "/oee", "OEE", "est-oee", format::percent),
        ),
        Category::Inventory => (
            "Nivel promedio",
            "Existencia disponible promedio en el tiempo, en la unidad de cada material (entre \
             paréntesis). De mayor a menor.",
            bars(
                plant,
                r,
                c,
                "/nivel",
                "Nivel promedio",
                "est-inventario",
                format::number,
            ),
        ),
        Category::Transport => (
            "Utilización de la flota",
            "Tiempo cargando, andando o descargando entre el tiempo medido, por vehículo y              banda, y el promedio de la flota. El detalle está en «Logística y transporte».",
            bars(
                plant,
                r,
                c,
                "/utilizacion",
                "Utilización",
                "est-transporte",
                format::percent,
            ),
        ),
    };
    form::section(title, help, cx)
        .child(body)
        .into_any_element()
}
