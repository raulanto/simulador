//! Qué le falta a un interbloqueo para guardarse, por campo, para mostrarlo bajo cada campo.

use super::Interlock;
use crate::project::Project;

impl Interlock {
    /// Problemas por campo («id», «equipo», «descripción», «condiciones», «retardo»).
    pub fn problems(&self, project: &Project) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if self.id.0.trim().is_empty() {
            out.push(("id", "falta el id".into()));
        }
        if project.equipment(&self.equipment_id).is_none() {
            out.push(("equipo", "elige el equipo que protege".into()));
        }
        if self.description.trim().is_empty() {
            out.push(("descripción", "di en palabras qué protege".into()));
        }
        if self.conditions.is_empty() {
            out.push(("condiciones", "agrega al menos una condición".into()));
        }
        for c in &self.conditions {
            if let Some(id) = c.sensor()
                && project.sensor(id).is_none()
            {
                out.push(("condiciones", format!("sensor inexistente: {id}")));
            }
            if let Some(id) = c.equipment()
                && project.equipment(id).is_none()
            {
                out.push(("condiciones", format!("equipo inexistente: {id}")));
            }
        }
        if !(self.delay_s.is_finite() && (0.0..=3600.0).contains(&self.delay_s)) {
            out.push(("retardo", "entre 0 y 3600 s".into()));
        }
        if self
            .bypass
            .as_ref()
            .is_some_and(|b| b.reason.trim().is_empty())
        {
            out.push(("bypass", "un puenteo necesita motivo".into()));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::condition::Condition;
    use crate::id::ElementId;
    use crate::test_support::project;

    #[test]
    fn empty_interlock_reports_each_field() {
        let p = project();
        let fields: Vec<_> = Interlock::default()
            .problems(&p)
            .into_iter()
            .map(|(f, _)| f)
            .collect();
        assert_eq!(fields, ["id", "equipo", "descripción", "condiciones"]);
        let ok = Interlock {
            id: ElementId::new("il-1"),
            equipment_id: p.equipment[0].id.clone(),
            description: "nivel".into(),
            conditions: vec![Condition::SensorAtMost {
                sensor_id: p.sensors[0].id.clone(),
                value: 90.0,
            }],
            ..Default::default()
        };
        assert!(ok.problems(&p).is_empty());
    }
}
