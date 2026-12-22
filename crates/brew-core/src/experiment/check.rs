//! Lo que impide correr un experimento, con el motivo.

use super::Experiment;
use crate::project::Project;

pub const MAX_REPLICATIONS: u32 = 1000;

pub fn problems(p: &Project, e: &Experiment) -> Vec<String> {
    field_problems(p, e).into_iter().map(|(_, m)| m).collect()
}

/// Igual que `problems`, con el campo al que toca cada motivo (`name`, `replications`,
/// `duration`, `warmup`, `responses`, `sequence`, `overrides`), para mostrarlo bajo el campo.
pub fn field_problems(p: &Project, e: &Experiment) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if e.name.trim().is_empty() {
        out.push(("name", "el experimento necesita un nombre".into()));
    }
    if !(1..=MAX_REPLICATIONS).contains(&e.replications) {
        out.push((
            "replications",
            format!("las réplicas van de 1 a {MAX_REPLICATIONS}"),
        ));
    }
    if !(e.duration_s > 0.0 && e.duration_s.is_finite()) {
        out.push(("duration", "la duración debe ser mayor que 0 s".into()));
    }
    if !(0.0..e.duration_s).contains(&e.warmup_s) {
        out.push((
            "warmup",
            "el calentamiento debe ser menor que la duración".into(),
        ));
    }
    if e.responses.is_empty() {
        out.push(("responses", "elige al menos una variable a medir".into()));
    }
    if let Some(s) = &e.start_sequence
        && p.sequence(s).is_none()
    {
        out.push(("sequence", format!("no hay secuencia {s}")));
    }
    for r in &e.responses {
        if let Some(id) = r.sensor()
            && p.sensor(id).is_none()
        {
            out.push(("responses", format!("no hay sensor {id}")));
        }
        if let super::ResponseKind::Stock { material_id } = r
            && p.inventory.material(material_id).is_none()
        {
            out.push(("responses", format!("no hay material {material_id}")));
        }
        if let Some(src) = r.formula()
            && let Err(e) = crate::formula::parse(src)
        {
            out.push(("responses", format!("fórmula: {e}")));
        }
    }
    for o in &e.overrides {
        if let super::Override::Power {
            equipment_id,
            watts,
        } = o
        {
            if p.equipment(equipment_id).is_none() {
                out.push(("overrides", format!("no hay equipo {equipment_id}")));
            }
            if watts.is_nan() || *watts < 0.0 {
                out.push(("overrides", "la potencia no puede ser negativa".into()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ElementId;

    #[test]
    fn each_problem_names_its_field() {
        let p = Project::new("x");
        let mut e = Experiment::new(ElementId::new("exp-001"), " ");
        e.replications = 0;
        e.warmup_s = e.duration_s;
        e.responses.clear();
        let fields: Vec<&str> = field_problems(&p, &e).iter().map(|(f, _)| *f).collect();
        assert_eq!(fields, ["name", "replications", "warmup", "responses"]);
        assert_eq!(problems(&p, &e).len(), 4);
    }
}
