//! Problemas de la configuración de transporte, en español.

use super::Transport;
use crate::project::Project;

pub fn problems(project: &Project, t: &Transport) -> Vec<String> {
    let mut out = Vec::new();
    let node = |id: &crate::id::ElementId, what: &str, out: &mut Vec<String>| {
        if t.node(id).is_none() {
            out.push(format!("{what}: el nodo «{id}» no existe"));
        }
    };
    let mut ids: Vec<&str> = Vec::new();
    for n in &t.nodes {
        if ids.contains(&n.id.0.as_str()) {
            out.push(format!("nodo «{}» repetido", n.id));
        }
        ids.push(&n.id.0);
        if !(n.x_mm.is_finite() && n.y_mm.is_finite()) {
            out.push(format!("nodo «{}»: posición inválida", n.id));
        }
    }
    for s in &t.segments {
        node(&s.from, &format!("segmento «{}»", s.id), &mut out);
        node(&s.to, &format!("segmento «{}»", s.id), &mut out);
        if s.from == s.to {
            out.push(format!(
                "segmento «{}»: empieza y termina en el mismo nodo",
                s.id
            ));
        }
        if s.length_m.is_some_and(|l| !(l.is_finite() && l > 0.0)) {
            out.push(format!(
                "segmento «{}»: el largo debe ser mayor que 0",
                s.id
            ));
        }
    }
    let pos = |v: f64| v.is_finite() && v > 0.0;
    for v in &t.vehicles {
        let what = format!("vehículo «{}»", v.name);
        node(&v.home, &what, &mut out);
        if !(pos(v.speed_loaded) && pos(v.speed_empty)) {
            out.push(format!("{what}: las velocidades deben ser mayores que 0"));
        }
        if !(v.load_s >= 0.0 && v.unload_s >= 0.0 && v.capacity >= 0.0) {
            out.push(format!(
                "{what}: tiempos y capacidad no pueden ser negativos"
            ));
        }
        if v.cost_per_h < 0.0 || v.cost_per_km < 0.0 {
            out.push(format!("{what}: los costos no pueden ser negativos"));
        }
        if let Some(b) = &v.battery {
            node(&b.charger, &what, &mut out);
            if !(pos(b.autonomy_min) && pos(b.charge_min) && (0.0..100.0).contains(&b.low_pct)) {
                out.push(format!(
                    "{what}: autonomía y carga mayores que 0 y umbral de 0 a 100 %"
                ));
            }
        }
        if let Some(e) = &v.equipment_id
            && project.equipment(e).is_none()
        {
            out.push(format!("{what}: el equipo «{e}» no existe"));
        }
    }
    for c in &t.conveyors {
        let what = format!("banda «{}»", c.name);
        node(&c.from, &what, &mut out);
        node(&c.to, &what, &mut out);
        if !(pos(c.length_m) && pos(c.speed) && pos(c.cell_m)) || c.cell_m > c.length_m {
            out.push(format!(
                "{what}: largo, velocidad y celda mayores que 0, y la celda cabe en la banda"
            ));
        }
    }
    for m in &t.moves {
        let what = m.kind.label();
        node(&m.from, what, &mut out);
        node(&m.to, what, &mut out);
        if let Some(c) = &m.conveyor {
            if t.conveyor(c).is_none() {
                out.push(format!("{what}: la banda «{c}» no existe"));
            }
        } else if super::shortest(t, &m.from, &m.to).is_none() {
            out.push(format!("{what}: no hay ruta de «{}» a «{}»", m.from, m.to));
        }
        if t.moves.iter().filter(|x| x.kind == m.kind).count() > 1 {
            out.push(format!("{what}: hay más de una regla"));
        }
    }
    out.dedup();
    out
}

/// Avisos de un nodo Transport de una secuencia, para el editor.
pub fn trip_issues(p: &Project, s: &crate::sequence::StepParams) -> Vec<String> {
    let t = &p.transport;
    let mut out = Vec::new();
    let (Some(from), Some(to)) = (&s.from_node, &s.to_node) else {
        out.push("Falta el origen o el destino del viaje".into());
        return out;
    };
    for n in [from, to] {
        if t.node(n).is_none() {
            out.push(format!("«{n}» no es un nodo de la red de transporte"));
        }
    }
    if out.is_empty() && super::shortest(t, from, to).is_none() {
        out.push(format!("No hay ruta de «{from}» a «{to}»: sale por «No»"));
    }
    if !t
        .vehicles
        .iter()
        .any(|v| s.vehicle_kind.is_none_or(|k| k == v.kind))
    {
        out.push("No hay vehículo que lo lleve: sale por «No»".into());
    }
    out
}
