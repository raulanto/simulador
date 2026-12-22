//! Lo que pasa ahora: tarjetas, OEE por equipo con sus factores, Pareto de paros y órdenes.

use brew_core::Plant;
use brew_core::manufacturing::{LOSSES, Oee, OrderState, pareto};
use ely_gpui_component::{
    charts::{BarChart, Series},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};

use crate::views::format;
use crate::views::statistics::tile;

/// (tag, OEE) de los equipos con algo de manufactura.
fn measured(plant: &Plant) -> Vec<(String, Oee, u32, f64)> {
    let p = &plant.project;
    let m = &p.manufacturing;
    let run = plant.manufacturing();
    p.equipment
        .iter()
        .filter_map(|e| {
            let x = run.machine(&e.id)?;
            let relevant = m.failure(&e.id).is_some()
                || m.plans.iter().any(|pl| pl.equipment_id == e.id)
                || m.calendar_of(&e.id).is_some()
                || p.ideal_cycle_s(&e.id).is_some()
                || x.total > 0
                || x.failures > 0;
            relevant.then(|| {
                (
                    e.tag.clone(),
                    Oee::of(x, p.ideal_cycle_s(&e.id)),
                    x.failures,
                    x.repair_h,
                )
            })
        })
        .collect()
}

pub(super) fn tiles(plant: &Plant, cx: &App) -> AnyElement {
    let m = &plant.project.manufacturing;
    let run = plant.manufacturing();
    let rows = measured(plant);
    let avg = if rows.is_empty() {
        f64::NAN
    } else {
        rows.iter().map(|r| r.1.oee()).sum::<f64>() / rows.len() as f64
    };
    let (failures, repair_h, pm_h) = run.totals();
    let open = run
        .orders
        .iter()
        .filter(|o| !matches!(o.state, OrderState::Done { .. }))
        .count();
    let techs = if m.technicians == 0 {
        format!("{} sin límite", run.busy)
    } else {
        format!("{} de {}", run.busy, m.technicians)
    };
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(tile("mt-t-oee", "OEE promedio", format::percent(100.0 * avg), format!("{} equipos", rows.len()), "Promedio simple del OEE de los equipos con fallas, turnos, mantenimiento o ciclo ideal.", cx))
        .child(tile("mt-t-fallas", "Fallas", failures.to_string(), format!("{} h reparando", format::number(repair_h)), "Desde el arranque o el último reinicio de estadísticas.", cx))
        .child(tile("mt-t-ordenes", "Órdenes abiertas", open.to_string(), format!("{} h de preventivo", format::number(pm_h)), "Preventivos que esperan técnico o están en curso.", cx))
        .child(tile("mt-t-tecnicos", "Técnicos ocupados", techs, m.clock.label(plant.sim_time_s), "Reparaciones y preventivos en curso; abajo, el día y la hora de la simulación.", cx))
        .into_any_element()
}

pub(super) fn oee_table(plant: &Plant, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let rows = measured(plant);
    if rows.is_empty() {
        return div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Ningún equipo tiene fallas, turnos, mantenimiento ni ciclo ideal todavía.")
            .into_any_element();
    }
    let cell = |t: String, w: f32| div().w(px(w)).text_sm().child(t);
    let pct = |v: f64| format::percent(100.0 * v);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .gap_2()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(cell("Equipo".into(), 90.0))
                .child(cell("OEE".into(), 70.0))
                .child(cell("Disponib.".into(), 80.0))
                .child(cell("Rendim.".into(), 80.0))
                .child(cell("Calidad".into(), 80.0))
                .child(cell("Piezas".into(), 70.0))
                .child(cell("Fallas".into(), 60.0))
                .child(div().flex_1().child("Pérdida mayor")),
        )
        .children(rows.into_iter().map(|(tag, o, failures, _)| {
            let worst = LOSSES
                .iter()
                .zip(o.losses_h)
                .filter(|(_, h)| *h > 0.0)
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map_or("—".to_string(), |(n, h)| {
                    format!("{n}: {} h", format::number(h))
                });
            div()
                .flex()
                .gap_2()
                .py_1()
                .border_b_1()
                .border_color(colors.border)
                .child(cell(tag, 90.0))
                .child(cell(pct(o.oee()), 70.0))
                .child(cell(pct(o.availability), 80.0))
                .child(cell(pct(o.performance), 80.0))
                .child(cell(pct(o.quality), 80.0))
                .child(cell(o.total.to_string(), 70.0))
                .child(cell(failures.to_string(), 60.0))
                .child(div().flex_1().text_xs().child(worst))
        }))
        .into_any_element()
}

pub(super) fn pareto_chart(plant: &Plant, cx: &App) -> AnyElement {
    let run = plant.manufacturing();
    let rows = pareto(&run.downtime, run.since_s, plant.sim_time_s, None);
    if rows.is_empty() {
        return div()
            .text_sm()
            .text_color(cx.theme().colors.fg_muted)
            .child("Sin paros todavía.")
            .into_any_element();
    }
    let labels: Vec<String> = rows
        .iter()
        .map(|r| {
            format!(
                "{} ({} · {:.0} %)",
                r.cause.label(),
                r.count,
                r.cumulative_pct
            )
        })
        .collect();
    BarChart::new("mt-pareto", labels)
        .horizontal()
        .series(Series::new("Horas", rows.iter().map(|r| r.hours)))
        .format(format::number)
        .w_full()
        .h(px(40.0 + 28.0 * rows.len() as f32))
        .into_any_element()
}

pub(super) fn orders(plant: &Plant, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let m = &p.manufacturing;
    let run = plant.manufacturing();
    let tag = |id: &brew_core::ElementId| p.equipment(id).map_or(id.0.clone(), |e| e.tag.clone());
    let now = plant.sim_time_s;
    let mut lines: Vec<(String, bool)> = Vec::new();
    for (id, x) in &run.machines {
        if let Some(r) = &x.repair {
            lines.push((
                match r.until_s {
                    None => format!("Falla de {}: espera técnico", tag(id)),
                    Some(u) => format!(
                        "Reparando {}: faltan {} h",
                        tag(id),
                        format::number((u - now) / 3600.0)
                    ),
                },
                true,
            ));
        }
    }
    for o in run.orders.iter().rev().take(12) {
        let name = m
            .plan(&o.plan_id)
            .map_or(o.plan_id.0.clone(), |pl| pl.name.clone());
        let at = |s: f64| m.clock.label(s);
        lines.push(match o.state {
            OrderState::Waiting => (
                format!("Espera técnico · «{name}» en {}", tag(&o.equipment_id)),
                true,
            ),
            OrderState::Working { until_s } => (
                format!(
                    "En curso · «{name}» en {}, termina {}",
                    tag(&o.equipment_id),
                    at(until_s)
                ),
                true,
            ),
            OrderState::Done { at_s } => (
                format!("Hecho · «{name}» en {}, {}", tag(&o.equipment_id), at(at_s)),
                false,
            ),
        });
    }
    if lines.is_empty() {
        lines.push((
            "Sin órdenes todavía: corre la simulación o usa «Hacer ahora» en un plan.".into(),
            false,
        ));
    }
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(lines.into_iter().map(|(t, open)| {
            div()
                .text_sm()
                .text_color(if open { colors.fg } else { colors.fg_muted })
                .child(t)
        }))
        .into_any_element()
}
