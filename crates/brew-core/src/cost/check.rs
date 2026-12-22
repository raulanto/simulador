//! Problemas de la configuración de costos que se ven sin correr: fórmulas que no se leen,
//! recursos o materiales que ya no existen, horas fuera del día.

use super::{CostSettings, Rate};
use crate::project::Project;

pub fn problems(p: &Project, s: &CostSettings) -> Vec<String> {
    let mut out = Vec::new();
    let mut rate = |what: String, r: &Rate| {
        if let Rate::Formula(f) = r
            && let Err(e) = crate::formula::parse(f.trim_start_matches('='))
        {
            out.push(format!("{what}: {e}"));
        }
        if let Rate::Value(v) = r
            && (!v.is_finite() || *v < 0.0)
        {
            out.push(format!("{what}: no puede ser negativo"));
        }
    };
    rate("Energía base".into(), &s.energy.per_kwh);
    rate("Energía intermedia".into(), &s.energy.mid_per_kwh);
    rate("Energía punta".into(), &s.energy.peak_per_kwh);
    rate("Cargo por demanda".into(), &s.energy.demand_per_kw);
    rate("Merma".into(), &s.scrap_pct);
    rate("Espera de entidades".into(), &s.wait_per_h);
    rate("Costo por hora de entidad".into(), &s.entity_per_h);
    rate("Hora de técnico".into(), &s.technician_per_h);
    rate("Refacciones por falla".into(), &s.per_failure);
    for r in std::iter::once(&s.default_resource).chain(&s.resources) {
        for (n, x) in [
            ("ocupado", &r.busy_per_h),
            ("ocioso", &r.idle_per_h),
            ("por uso", &r.per_use),
        ] {
            rate(format!("Recurso {}: {n}", r.resource_id), x);
        }
    }
    for l in &s.labor {
        for (n, x) in [
            ("operadores", &l.operators),
            ("costo por hora", &l.per_hour),
            ("recargo", &l.surcharge_pct),
        ] {
            rate(format!("{}: {n}", l.role), x);
        }
    }
    for sv in &s.services {
        for (n, x) in [
            ("precio", &sv.price),
            ("por lote", &sv.per_batch),
            ("por hora", &sv.per_hour),
        ] {
            rate(format!("{}: {n}", sv.name), x);
        }
    }
    for o in &s.overheads {
        rate(o.name.clone(), &o.amount);
    }
    for m in &s.materials {
        rate(format!("Costo estándar {}", m.material_id), &m.per_unit);
    }
    let modules = || {
        p.sequences
            .iter()
            .flat_map(|q| q.steps.iter())
            .map(|st| &st.id)
    };
    for r in &s.resources {
        if p.equipment(&r.resource_id).is_none() && !modules().any(|id| id == &r.resource_id) {
            out.push(format!("Recurso {}: ya no existe", r.resource_id));
        }
    }
    for m in &s.materials {
        if p.inventory.material(&m.material_id).is_none() {
            out.push(format!(
                "Costo estándar: el material {} ya no existe",
                m.material_id
            ));
        }
    }
    let e = &s.energy;
    if !(0.0..24.0).contains(&e.start_hour) {
        out.push("Energía: la hora de inicio va de 0 a 23".into());
    }
    for (a, b) in e.mid_hours.iter().chain(&e.peak_hours) {
        if a >= b || *b > 24 {
            out.push(format!("Energía: el horario {a}–{b} no es válido"));
        }
    }
    if s.currency.code.trim().is_empty() {
        out.push("Moneda: falta el código".into());
    }
    out
}
