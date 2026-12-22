//! Lo que impide guardar la configuración de manufactura.

use std::collections::BTreeSet;

use super::Manufacturing;
use crate::id::ElementId;
use crate::project::Project;

fn in_day(h: f64) -> bool {
    h.is_finite() && (0.0..=24.0).contains(&h)
}

pub fn problems(p: &Project, m: &Manufacturing) -> Vec<String> {
    let mut out = Vec::new();
    let tag = |id: &ElementId| p.equipment(id).map(|e| e.tag.clone());
    let step = |id: &ElementId| {
        p.sequences
            .iter()
            .flat_map(|s| &s.steps)
            .any(|s| &s.id == id)
    };
    if m.clock.start_weekday > 6 || !in_day(m.clock.start_hour) {
        out.push("El día de inicio va de lunes a domingo y la hora de 0 a 24".into());
    }
    let mut seen = BTreeSet::new();
    for f in &m.failures {
        let Some(t) = tag(&f.equipment_id) else {
            out.push(format!(
                "Falla de un equipo que no existe: {}",
                f.equipment_id
            ));
            continue;
        };
        if !seen.insert(&f.equipment_id) {
            out.push(format!("{t} tiene dos modelos de falla"));
        }
        if let Some(why) = f.ttf.problem() {
            out.push(format!("{t}, tiempo entre fallas: {why}"));
        }
        if let Some(why) = f.ttr.problem() {
            out.push(format!("{t}, tiempo de reparación: {why}"));
        }
    }
    for pl in &m.plans {
        let who = tag(&pl.equipment_id);
        if who.is_none() {
            out.push(format!("«{}» es de un equipo que no existe", pl.name));
        }
        if pl.name.trim().is_empty() {
            out.push("Un plan de mantenimiento no tiene nombre".into());
        }
        let ok = |v: f64| v.is_finite() && v > 0.0;
        if !ok(pl.duration_h) {
            out.push(format!("«{}»: la duración debe ser mayor que 0", pl.name));
        }
        if !ok(pl.trigger.amount()) {
            out.push(format!("«{}»: la frecuencia debe ser mayor que 0", pl.name));
        }
    }
    let mut members = BTreeSet::new();
    for c in &m.calendars {
        if c.name.trim().is_empty() {
            out.push("Un calendario no tiene nombre".into());
        }
        if !c.days.iter().any(|d| *d) {
            out.push(format!("«{}» no tiene días laborables", c.name));
        }
        for s in c.shifts.iter().map(|s| &s.span).chain(&c.breaks) {
            if !in_day(s.start_h) || !in_day(s.end_h) || s.start_h >= 24.0 {
                out.push(format!(
                    "«{}»: {} no es un horario de 0 a 24",
                    c.name,
                    s.label()
                ));
            }
        }
        for id in &c.members {
            if tag(id).is_none() && !step(id) {
                out.push(format!("«{}» tiene un miembro que no existe: {id}", c.name));
            }
            if !members.insert(id) {
                out.push(format!("{id} está en dos calendarios"));
            }
        }
    }
    for c in &m.cycles {
        match tag(&c.equipment_id) {
            None => out.push(format!(
                "Ciclo ideal de un equipo que no existe: {}",
                c.equipment_id
            )),
            Some(t) if !(c.cycle_s.is_finite() && c.cycle_s > 0.0) => {
                out.push(format!("{t}: el ciclo ideal debe ser mayor que 0 s"))
            }
            _ => {}
        }
    }
    out
}
