//! «oee [TAG]» y «mantenimiento [hacer PLAN]» (ADR 0012).

use super::{ConsoleError, Request};
use crate::Project;
use crate::command::Command;
use crate::manufacturing::{Oee, OrderState, pareto};
use crate::plant::Plant;

pub(super) fn parse_oee(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    match rest {
        [] => Ok(Request::Oee(None)),
        [tag] => project
            .equipment
            .iter()
            .find(|e| e.tag.eq_ignore_ascii_case(tag) || e.id.0 == *tag)
            .map(|e| Request::Oee(Some(e.id.0.clone())))
            .ok_or_else(|| ConsoleError::Invalid((*tag).into())),
        [_, other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

pub(super) fn parse_maintenance(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    match rest {
        [] => Ok(Request::Maintenance),
        ["hacer", plan] => project
            .manufacturing
            .plans
            .iter()
            .find(|p| p.id.0.eq_ignore_ascii_case(plan) || p.name.eq_ignore_ascii_case(plan))
            .map(|p| {
                Request::Run(Command::RunMaintenance {
                    plan_id: p.id.clone(),
                })
            })
            .ok_or_else(|| ConsoleError::Invalid((*plan).into())),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

fn pct(v: f64) -> String {
    format!("{:.1} %", 100.0 * v)
}

/// OEE por equipo (o de uno) con sus factores y las causas de paro.
pub fn oee_answer(plant: &Plant, id: Option<&str>) -> Vec<String> {
    let p = &plant.project;
    let run = plant.manufacturing();
    let mut out = Vec::new();
    for e in p
        .equipment
        .iter()
        .filter(|e| id.is_none_or(|i| e.id.0 == i))
    {
        let Some(m) = run.machine(&e.id) else {
            continue;
        };
        let ideal = p.manufacturing.ideal_cycle_s(&e.id);
        if id.is_none()
            && m.total == 0
            && m.failures == 0
            && m.times.failure == 0.0
            && ideal.is_none()
        {
            continue;
        }
        let o = Oee::of(m, ideal);
        out.push(format!(
            "{}: OEE {} = disponibilidad {} × rendimiento {} × calidad {} · {} piezas, {} buenas, {} fallas",
            e.tag,
            pct(o.oee()),
            pct(o.availability),
            pct(o.performance),
            pct(o.quality),
            o.total,
            o.good,
            m.failures
        ));
        if id.is_some() {
            for (name, h) in crate::manufacturing::LOSSES.iter().zip(o.losses_h) {
                if h > 0.0 {
                    out.push(format!("  {name}: {h:.2} h"));
                }
            }
        }
    }
    let only = id.map(crate::ElementId::new);
    let rows = pareto(&run.downtime, run.since_s, plant.sim_time_s, only.as_ref());
    if !rows.is_empty() {
        out.push("Paros por causa:".into());
        out.extend(rows.iter().map(|r| {
            format!(
                "  {}: {:.2} h en {} paros ({:.0} % acumulado)",
                r.cause.label(),
                r.hours,
                r.count,
                r.cumulative_pct
            )
        }));
    }
    if out.is_empty() {
        out.push(
            "Sin datos de OEE: agrega fallas, turnos o un ciclo ideal en «Mantenimiento y turnos»"
                .into(),
        );
    }
    out
}

/// Órdenes abiertas, próximos preventivos, técnicos y turnos de ahora.
pub fn maintenance_answer(plant: &Plant) -> Vec<String> {
    let p = &plant.project;
    let m = &p.manufacturing;
    let run = plant.manufacturing();
    let tag = |id: &crate::ElementId| p.equipment(id).map_or(id.0.clone(), |e| e.tag.clone());
    let techs = if m.technicians == 0 {
        "sin límite".to_string()
    } else {
        format!("{} de {}", run.busy, m.technicians)
    };
    let mut out = vec![format!(
        "{} · técnicos ocupados: {techs}",
        m.clock.label(plant.sim_time_s)
    )];
    for o in &run.orders {
        let name = m
            .plan(&o.plan_id)
            .map_or(o.plan_id.0.clone(), |pl| pl.name.clone());
        match o.state {
            OrderState::Waiting => out.push(format!(
                "Espera técnico: «{name}» en {}",
                tag(&o.equipment_id)
            )),
            OrderState::Working { until_s } => out.push(format!(
                "En curso: «{name}» en {}, termina en {:.2} h",
                tag(&o.equipment_id),
                (until_s - plant.sim_time_s) / 3600.0
            )),
            OrderState::Done { .. } => {}
        }
    }
    for (id, mc) in &run.machines {
        if let Some(r) = &mc.repair {
            out.push(match r.until_s {
                None => format!("Falla de {}: espera técnico", tag(id)),
                Some(u) => format!(
                    "Reparando {}: {:.2} h más",
                    tag(id),
                    (u - plant.sim_time_s) / 3600.0
                ),
            });
        }
    }
    for pl in m.plans.iter().filter(|pl| pl.enabled) {
        let done = run
            .orders
            .iter()
            .filter(|o| o.plan_id == pl.id && matches!(o.state, OrderState::Done { .. }))
            .count();
        out.push(format!(
            "Plan «{}» ({}): {}, {} hechos",
            pl.name,
            tag(&pl.equipment_id),
            pl.trigger.label(),
            done
        ));
    }
    for c in &m.calendars {
        let cap = c.capacity_at(&m.clock, plant.sim_time_s);
        out.push(format!(
            "Calendario «{}»: {}",
            c.name,
            if cap > 0 {
                format!("en turno, capacidad {cap}")
            } else {
                "fuera de turno".into()
            }
        ));
    }
    if out.len() == 1 {
        out.push("Sin planes ni órdenes: configúralos en «Mantenimiento y turnos»".into());
    }
    out
}
