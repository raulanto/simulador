//! Tablas de la flota y de los viajes.

use brew_core::Plant;
use brew_core::transport::JobState;
use ely_gpui_component::{
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};

use crate::views::format;

fn cell(text: impl Into<String>, w: f32) -> gpui::Div {
    div().w(px(w)).flex_none().text_sm().child(text.into())
}

fn head(cols: &[(&str, f32)], cx: &App) -> gpui::Div {
    let colors = &cx.theme().colors;
    div()
        .flex()
        .gap_2()
        .pb_1()
        .border_b_1()
        .border_color(colors.border)
        .text_color(colors.fg_muted)
        .children(cols.iter().map(|(t, w)| cell(*t, *w)))
}

fn empty(text: &'static str, cx: &App) -> AnyElement {
    div()
        .text_sm()
        .text_color(cx.theme().colors.fg_muted)
        .child(text)
        .into_any_element()
}

pub(super) fn vehicles(plant: &Plant, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let t = &plant.project.transport;
    if t.vehicles.is_empty() && t.conveyors.is_empty() {
        return empty(
            "No hay vehículos ni bandas: agrégalos en la configuración.",
            cx,
        );
    }
    let run = plant.transport();
    let span = (plant.sim_time_s - run.since_s).max(1.0);
    let cols = [
        ("Vehículo", 190.0),
        ("Estado", 150.0),
        ("En", 120.0),
        ("Viajes", 70.0),
        ("En vacío", 70.0),
        ("Distancia", 90.0),
        ("Utilización", 90.0),
        ("Espera por carril", 120.0),
        ("Batería", 70.0),
    ];
    let rows = t.vehicles.iter().enumerate().map(|(i, v)| {
        let s = run.vehicles.get(i).cloned().unwrap_or_default();
        let tone = if s.down {
            Tone::Danger
        } else if s.blocked {
            Tone::Warning
        } else if s.job.is_some() {
            Tone::Info
        } else {
            Tone::Neutral
        };
        let at = t.node(&s.at).map_or(v.home.0.clone(), |n| n.name.clone());
        div()
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .child(cell(format!("{} · {}", v.name, v.kind.label()), 190.0))
            .child(
                div()
                    .w(px(150.0))
                    .child(Badge::new(s.label()).tone(tone).dot()),
            )
            .child(cell(at, 120.0))
            .child(cell(s.trips.to_string(), 70.0))
            .child(cell(s.empty_trips.to_string(), 70.0))
            .child(cell(format::value(s.distance_m / 1000.0, "km"), 90.0))
            .child(cell(format::percent(100.0 * s.busy_s / span), 90.0))
            .child(cell(format::duration(s.congestion_s), 120.0))
            .child(cell(
                v.battery
                    .as_ref()
                    .map_or("—".into(), |_| format::percent(s.battery_pct)),
                70.0,
            ))
    });
    let belts = t.conveyors.iter().map(|c| {
        let s = run.conveyors.get(&c.id).cloned().unwrap_or_default();
        div()
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .child(cell(format!("{} · banda", c.name), 190.0))
            .child(cell(format!("{} cargas encima", s.items.len()), 150.0))
            .child(cell(format!("{} → {}", c.from, c.to), 120.0))
            .child(cell(s.carried.to_string(), 70.0))
            .child(cell("—", 70.0))
            .child(cell(format::value(c.length_m, "m"), 90.0))
            .child(cell(format::percent(100.0 * s.busy_s / span), 90.0))
    });
    div()
        .flex()
        .flex_col()
        .child(head(&cols, cx))
        .children(rows)
        .children(belts)
        .into_any_element()
}

pub(super) fn jobs(plant: &Plant, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let run = plant.transport();
    if run.jobs.is_empty() {
        return empty("Aún no hay viajes en esta corrida.", cx);
    }
    let t = &plant.project.transport;
    let name = |id: &brew_core::ElementId| t.node(id).map_or(id.0.clone(), |n| n.name.clone());
    let cols = [
        ("Viaje", 60.0),
        ("Qué", 220.0),
        ("De", 150.0),
        ("A", 150.0),
        ("Pedido", 90.0),
        ("Estado", 160.0),
    ];
    // Los pendientes primero; de los entregados, los 20 más recientes.
    let mut list: Vec<_> = run.waiting().collect();
    list.extend(
        run.jobs
            .iter()
            .rev()
            .filter(|j| j.state == JobState::Delivered)
            .take(20),
    );
    let rows = list.into_iter().map(|j| {
        let (state, tone) = match j.state {
            JobState::Waiting => ("Espera vehículo".to_string(), Tone::Warning),
            JobState::Assigned(i) => (
                t.vehicles
                    .get(i)
                    .map_or("En camino".into(), |v| format!("Con {}", v.name)),
                Tone::Info,
            ),
            JobState::OnConveyor => ("En la banda".into(), Tone::Info),
            JobState::Delivered => ("Entregado".into(), Tone::Success),
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .child(cell(j.id.to_string(), 60.0))
            .child(cell(format::short(&j.what, 30), 220.0))
            .child(cell(name(&j.from), 150.0))
            .child(cell(name(&j.to), 150.0))
            .child(cell(format::clock(j.created_s), 90.0))
            .child(div().w(px(160.0)).child(Badge::new(state).tone(tone).dot()))
    });
    div()
        .flex()
        .flex_col()
        .child(head(&cols, cx))
        .children(rows)
        .into_any_element()
}
