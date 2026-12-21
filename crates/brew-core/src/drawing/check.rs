//! Lo que debe cumplir el dibujo para guardarse: códigos de área únicos, polígonos de al menos
//! tres vértices con superficie, jerarquía sin ciclos, anotaciones con sus puntos, líneas de
//! señal entre elementos que existen y una hoja válida.

use std::collections::HashSet;

use super::Drawing;
use crate::project::Project;

pub fn problem(p: &Project, d: &Drawing) -> Option<String> {
    let mut codes = HashSet::new();
    for a in &d.areas {
        if a.code.trim().is_empty() {
            return Some("cada área lleva un código (100, 200, A1…)".into());
        }
        if !codes.insert(a.code.trim()) {
            return Some(format!("el código de área {} está repetido", a.code));
        }
        if a.points.len() < 3 || a.area_m2() <= 0.0 {
            return Some(format!(
                "el área {} necesita al menos tres vértices que encierren algo",
                a.code
            ));
        }
        let mut at = a.parent.as_ref();
        let mut hops = 0;
        while let Some(parent) = at {
            let Some(up) = d.area(parent) else {
                return Some(format!(
                    "el área {} cuelga de un área que no existe",
                    a.code
                ));
            };
            hops += 1;
            if up.id == a.id || hops > d.areas.len() {
                return Some(format!("el área {} no puede contenerse a sí misma", a.code));
            }
            at = up.parent.as_ref();
        }
    }
    for n in &d.annotations {
        if n.points.len() < n.kind.points() {
            return Some(format!(
                "la anotación «{}» necesita {} puntos",
                n.kind.label(),
                n.kind.points()
            ));
        }
    }
    let exists = |id| p.sensor(id).is_some() || p.equipment(id).is_some();
    for l in &d.signals {
        if l.from == l.to {
            return Some("una línea de señal une dos elementos distintos".into());
        }
        if !exists(&l.from) || !exists(&l.to) {
            return Some("la línea de señal une un elemento que no existe".into());
        }
    }
    if d.guides.iter().any(|g| !g.at_mm.is_finite()) {
        return Some("una guía no tiene posición".into());
    }
    d.sheet.problem()
}
