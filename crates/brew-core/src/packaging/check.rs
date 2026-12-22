//! Lo que impide guardar la configuración de la línea.

use std::collections::BTreeSet;

use super::{Packaging, Role};
use crate::project::Project;

pub fn problems(p: &Project, k: &Packaging) -> Vec<String> {
    let mut out = Vec::new();
    if k.is_empty() {
        return out;
    }
    let pos = |x: f64| x.is_finite() && x > 0.0;
    if !pos(k.bottle_ml) {
        out.push("El volumen de la botella debe ser mayor que cero".into());
    }
    if !(k.fill_sd_ml.is_finite() && k.fill_sd_ml >= 0.0) {
        out.push("La variación del llenado no puede ser negativa".into());
    }
    if !(k.min_fill_ml.is_finite() && k.min_fill_ml >= 0.0 && k.min_fill_ml <= k.bottle_ml * 1.1) {
        out.push("El llenado mínimo va de 0 al volumen de la botella".into());
    }
    if k.case_size == 0 || k.cases_per_pallet == 0 {
        out.push("Las botellas por caja y las cajas por tarima deben ser al menos 1".into());
    }
    if !(k.co2_kg_per_bottle.is_finite() && k.co2_kg_per_bottle >= 0.0) {
        out.push("El CO₂ por botella no puede ser negativo".into());
    }
    if let Some(s) = &k.source_id
        && p.equipment(s).is_none()
    {
        out.push(format!("El tanque de origen no existe: {s}"));
    }
    let inv = &p.inventory;
    for (what, id) in [
        ("La botella", &k.bottle_id),
        ("La tapa", &k.cap_id),
        ("La etiqueta", &k.label_id),
        ("La caja", &k.case_id),
        ("El CO₂", &k.co2_id),
        ("El producto terminado", &k.product_id),
    ] {
        if let Some(id) = id
            && inv.material(id).is_none()
        {
            out.push(format!("{what} no está en el catálogo de materiales: {id}"));
        }
    }
    if k.product_id.is_none() {
        out.push("Falta el material del producto terminado".into());
    }
    let mut seen = BTreeSet::new();
    for s in &k.stations {
        let Some(e) = p.equipment(&s.equipment_id) else {
            out.push(format!("Máquina que no existe: {}", s.equipment_id));
            continue;
        };
        if !seen.insert(&s.equipment_id) {
            out.push(format!("{} está dos veces en la línea", e.tag));
        }
        if !pos(s.rate_per_min) {
            out.push(format!("{}: la velocidad debe ser mayor que cero", e.tag));
        }
        if !(s.reject_pct.is_finite() && (0.0..100.0).contains(&s.reject_pct)) {
            out.push(format!("{}: el rechazo va de 0 a menos de 100 %", e.tag));
        }
        if !(s.setup_min.is_finite() && s.setup_min >= 0.0) {
            out.push(format!(
                "{}: el cambio de formato no puede ser negativo",
                e.tag
            ));
        }
    }
    if !k.stations.iter().any(|s| s.role == Role::Filler) {
        out.push("La línea necesita una llenadora".into());
    }
    let order = |r: Role| k.stations.iter().position(|s| s.role == r);
    if let (Some(a), Some(b)) = (order(Role::CasePacker), order(Role::Palletizer))
        && b < a
    {
        out.push("La paletizadora va después de la encajonadora".into());
    }
    if let (Some(a), Some(f)) = (order(Role::CasePacker), order(Role::Filler))
        && a < f
    {
        out.push("La encajonadora va después de la llenadora".into());
    }
    if k.stations.iter().any(|s| s.role == Role::Palletizer)
        && !k.stations.iter().any(|s| s.role == Role::CasePacker)
    {
        out.push("La paletizadora necesita una encajonadora antes".into());
    }
    out
}
