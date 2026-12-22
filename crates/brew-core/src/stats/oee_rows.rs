//! Filas «OEE» del reporte (ADR 0012): OEE y sus tres factores, piezas, fallas, MTBF y MTTR
//! observados y horas de paro por causa, de cada equipo que tenga algo de manufactura.

use super::report::{Category, Report};
use crate::manufacturing::{Cause, Oee, pareto};
use crate::plant::Plant;

pub(super) fn rows(r: &mut Report, plant: &Plant) {
    let p = &plant.project;
    let mfg = &p.manufacturing;
    let run = plant.manufacturing();
    let c = Category::Oee;
    for e in &p.equipment {
        let Some(m) = run.machine(&e.id) else {
            continue;
        };
        let relevant = mfg.failure(&e.id).is_some()
            || mfg.plans.iter().any(|pl| pl.equipment_id == e.id)
            || mfg.calendar_of(&e.id).is_some()
            || p.ideal_cycle_s(&e.id).is_some()
            || m.total > 0
            || m.failures > 0;
        if !relevant {
            continue;
        }
        let o = Oee::of(m, p.ideal_cycle_s(&e.id));
        let (id, tag) = (e.id.0.as_str(), e.tag.as_str());
        r.push(c, id, tag, ("OEE", "oee", "%"), 100.0 * o.oee());
        r.push(
            c,
            id,
            tag,
            ("Disponibilidad", "disponibilidad", "%"),
            100.0 * o.availability,
        );
        r.push(
            c,
            id,
            tag,
            ("Rendimiento", "rendimiento", "%"),
            100.0 * o.performance,
        );
        r.push(c, id, tag, ("Calidad", "calidad", "%"), 100.0 * o.quality);
        r.push(
            c,
            id,
            tag,
            ("Tiempo planeado", "planeado", "h"),
            o.planned_h,
        );
        r.push(c, id, tag, ("Piezas", "piezas", ""), m.total as f64);
        r.push(c, id, tag, ("Buenas", "buenas", ""), m.good as f64);
        r.push(c, id, tag, ("Fallas", "fallas", ""), f64::from(m.failures));
        let up_h = (m.times.total() - m.times.failure - m.times.off_shift) / 3600.0;
        let n = f64::from(m.failures);
        r.push(
            c,
            id,
            tag,
            ("MTBF observado", "mtbf", "h"),
            if n > 0.0 { up_h / n } else { 0.0 },
        );
        r.push(
            c,
            id,
            tag,
            ("MTTR observado", "mttr", "h"),
            if n > 0.0 { m.repair_h / n } else { 0.0 },
        );
        let rows = pareto(&run.downtime, run.since_s, plant.sim_time_s, Some(&e.id));
        for cause in Cause::ALL {
            let h = rows
                .iter()
                .find(|x| x.cause == cause)
                .map_or(0.0, |x| x.hours);
            r.push(
                c,
                id,
                tag,
                (cause.label(), &format!("paro_{}", cause.key()), "h"),
                h,
            );
        }
    }
    line_rows(r, plant);
}

/// Filas de la línea de envasado: OEE de la línea y lo producido.
fn line_rows(r: &mut Report, plant: &Plant) {
    let k = &plant.project.packaging;
    let run = plant.packaging();
    if k.is_empty() || run.state == crate::packaging::LineState::Idle {
        return;
    }
    let c = Category::Oee;
    let (id, tag) = ("linea", "Línea de envasado");
    let oee = run.oee(k.bottleneck_per_s(), plant.sim_time_s);
    r.push(c, id, tag, ("OEE", "oee", "%"), 100.0 * oee);
    r.push(
        c,
        id,
        tag,
        ("Botellas buenas", "botellas", ""),
        run.bottles as f64,
    );
    r.push(c, id, tag, ("Cajas", "cajas", ""), run.cases as f64);
    r.push(c, id, tag, ("Tarimas", "tarimas", ""), run.pallets as f64);
    r.push(
        c,
        id,
        tag,
        ("Rechazadas", "rechazadas", ""),
        run.rejected as f64,
    );
    r.push(c, id, tag, ("Merma de cerveza", "merma", "L"), run.scrap_l);
    r.push(
        c,
        id,
        tag,
        ("Cerveza envasada", "envasada", "L"),
        run.filled_l - run.scrap_l,
    );
}
