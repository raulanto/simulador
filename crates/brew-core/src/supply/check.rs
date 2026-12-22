//! Lo que impide guardar el inventario y compras.

use super::{Rule, Safety, Supply};
use crate::project::Project;

pub fn problems(project: &Project, s: &Supply) -> Vec<String> {
    let inv = &project.inventory;
    let mut out = Vec::new();
    let num = |v: f64| v.is_finite() && v >= 0.0;
    let pos = |v: f64| v.is_finite() && v > 0.0;
    if !num(s.holding_pct_year) {
        out.push("el costo de mantener inventario no puede ser negativo".into());
    }
    for (i, p) in s.policies.iter().enumerate() {
        let name = inv
            .material(&p.material_id)
            .map(|m| m.name.clone())
            .unwrap_or_else(|| {
                out.push(format!(
                    "política {}: material inexistente {}",
                    i + 1,
                    p.material_id
                ));
                p.material_id.0.clone()
            });
        if s.policies[..i]
            .iter()
            .any(|q| q.material_id == p.material_id)
        {
            out.push(format!("{name}: tiene dos políticas"));
        }
        if inv.supplier(&p.supplier_id).is_none() {
            out.push(format!("{name}: proveedor inexistente {}", p.supplier_id));
        }
        if !num(p.demand_per_day) || !num(p.demand_sd_per_day) {
            out.push(format!("{name}: la demanda por día no puede ser negativa"));
        }
        match p.safety {
            Safety::Fixed(v) if !num(v) => out.push(format!(
                "{name}: el stock de seguridad no puede ser negativo"
            )),
            Safety::Service(l) if !(pos(l) && l < 1.0) => out.push(format!(
                "{name}: el nivel de servicio va entre 0 y 1 (sin incluirlos)"
            )),
            _ => {}
        }
        let bad = match p.rule {
            Rule::FixedQty { q } => !pos(q),
            Rule::UpTo { max } => !pos(max),
            Rule::Periodic { every_days, max } => !(pos(every_days) && pos(max)),
        };
        if bad {
            out.push(format!(
                "{name}: la cantidad, el máximo y el periodo deben ser mayores que 0"
            ));
        }
        if p.shelf_days.is_some_and(|d| !pos(d)) {
            out.push(format!("{name}: la vida de anaquel debe ser mayor que 0"));
        }
    }
    for (i, t) in s.terms.iter().enumerate() {
        let name = inv
            .supplier(&t.supplier_id)
            .map_or(t.supplier_id.0.clone(), |x| x.name.clone());
        if inv.supplier(&t.supplier_id).is_none() {
            out.push(format!("términos {}: proveedor inexistente {name}", i + 1));
        }
        if s.terms[..i].iter().any(|u| u.supplier_id == t.supplier_id) {
            out.push(format!("{name}: tiene dos términos de compra"));
        }
        if !t.lead_days.is_valid() {
            out.push(format!("{name}: el tiempo de entrega no es válido"));
        }
        if !num(t.min_order) || !num(t.multiple) || !num(t.order_cost) {
            out.push(format!(
                "{name}: mínimo, múltiplo y costo del pedido no pueden ser negativos"
            ));
        }
    }
    for d in &s.demand {
        let name = inv
            .material(&d.material_id)
            .map_or(d.material_id.0.clone(), |m| m.name.clone());
        if inv.material(&d.material_id).is_none() {
            out.push(format!("demanda: material inexistente {name}"));
        }
        if !d.every_h.is_valid() || d.every_h.mean() <= 0.0 || !d.quantity.is_valid() {
            out.push(format!(
                "demanda de {name}: el intervalo o la cantidad no son válidos"
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::supply::{Policy, Terms};
    use crate::{Distribution, ElementId};

    #[test]
    fn unknown_ids_and_bad_numbers_are_reported() {
        let p = Project::new("x");
        let s = Supply {
            policies: vec![Policy {
                material_id: ElementId::new("nada"),
                supplier_id: ElementId::new("nadie"),
                rule: Rule::FixedQty { q: 0.0 },
                demand_per_day: 1.0,
                demand_sd_per_day: 0.0,
                safety: Safety::Service(1.0),
                shelf_days: None,
            }],
            terms: vec![Terms {
                supplier_id: ElementId::new("nadie"),
                lead_days: Distribution::Fixed(-1.0),
                min_order: 0.0,
                multiple: 0.0,
                order_cost: 0.0,
            }],
            ..Supply::default()
        };
        let all = problems(&p, &s).join(" | ");
        for w in [
            "material inexistente",
            "proveedor inexistente",
            "nivel de servicio",
            "mayores que 0",
            "tiempo de entrega",
        ] {
            assert!(all.contains(w), "{w}: {all}");
        }
        assert!(problems(&p, &Supply::default()).is_empty());
    }
}
