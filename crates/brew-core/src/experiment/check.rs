//! Lo que impide correr un experimento, con el motivo.

use super::Experiment;
use crate::project::Project;

pub const MAX_REPLICATIONS: u32 = 1000;

pub fn problems(p: &Project, e: &Experiment) -> Vec<String> {
    let mut out = Vec::new();
    if e.name.trim().is_empty() {
        out.push("el experimento necesita un nombre".into());
    }
    if !(1..=MAX_REPLICATIONS).contains(&e.replications) {
        out.push(format!("las réplicas van de 1 a {MAX_REPLICATIONS}"));
    }
    if !(e.duration_s > 0.0 && e.duration_s.is_finite()) {
        out.push("la duración debe ser mayor que 0 s".into());
    }
    if !(0.0..e.duration_s).contains(&e.warmup_s) {
        out.push("el calentamiento debe ser menor que la duración".into());
    }
    if e.responses.is_empty() {
        out.push("elige al menos una variable a medir".into());
    }
    if let Some(s) = &e.start_sequence
        && p.sequence(s).is_none()
    {
        out.push(format!("no hay secuencia {s}"));
    }
    for r in &e.responses {
        if let Some(id) = r.sensor()
            && p.sensor(id).is_none()
        {
            out.push(format!("no hay sensor {id}"));
        }
        if let super::ResponseKind::Stock { material_id } = r
            && p.inventory.material(material_id).is_none()
        {
            out.push(format!("no hay material {material_id}"));
        }
    }
    for o in &e.overrides {
        if let super::Override::Power {
            equipment_id,
            watts,
        } = o
        {
            if p.equipment(equipment_id).is_none() {
                out.push(format!("no hay equipo {equipment_id}"));
            }
            if watts.is_nan() || *watts < 0.0 {
                out.push("la potencia no puede ser negativa".into());
            }
        }
    }
    out
}
