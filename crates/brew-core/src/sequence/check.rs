//! Avisos de un paso para el editor: lo que el proyecto no rechaza pero no hará lo que se
//! espera, y lo que dejaría de validar (equipo o sensor que ya no existe, valor fuera de rango).

use super::{Next, OnFail, Sequence, StepKind};
use crate::project::Project;

impl Sequence {
    /// Avisos del paso `i`, en español; vacío si está bien.
    pub fn step_issues(&self, i: usize, project: &Project) -> Vec<String> {
        let Some(s) = self.steps.get(i) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for a in &s.actions {
            if project.equipment(&a.equipment_id).is_none() {
                out.push(format!("El equipo {} ya no existe", a.equipment_id));
            }
        }
        for c in &s.advance {
            let Some(id) = c.sensor() else { continue };
            match (project.sensor(id), c.value()) {
                (None, _) => out.push(format!("El sensor {id} ya no existe")),
                (Some(sensor), Some(v)) if !(sensor.range.min..=sensor.range.max).contains(&v) => {
                    out.push(format!(
                        "{v} fuera del rango de {} ({} a {})",
                        sensor.tag, sensor.range.min, sensor.range.max
                    ))
                }
                _ => {}
            }
        }
        let p = &s.params;
        let decides =
            s.kind == StepKind::Decision || (s.kind == StepKind::Decide && p.chance.is_none());
        if decides && s.advance.is_empty() {
            out.push("La decisión no pregunta nada: siempre sale por «Sí»".into());
        }
        match s.kind {
            StepKind::Create if p.material_id.is_none() => {
                out.push("Sin material: solo genera entidades".into())
            }
            StepKind::Create if p.supplier_id.is_none() => out.push("Falta el proveedor".into()),
            StepKind::Module if p.duration.is_none() => {
                out.push("Sin tiempo de proceso: atiende al instante".into())
            }
            StepKind::Delay if p.duration.is_none() && s.advance.is_empty() => {
                out.push("Retardo sin tiempo".into())
            }
            StepKind::Predefined if p.call.is_none() => {
                out.push("No dice qué secuencia ejecuta".into())
            }
            StepKind::Separate if p.count < 2 => {
                out.push("Separar en menos de 2 no cambia nada".into())
            }
            StepKind::Assign if p.assign.is_empty() => out.push("No asigna ningún atributo".into()),
            StepKind::Transport => out.extend(crate::transport::trip_issues(project, p)),
            _ => {}
        }
        if !s.kind.branches() && s.on_fail != OnFail::Stop && s.timeout_s <= 0.0 && s.kind.acts() {
            out.push("Sin tiempo máximo el paso nunca falla".into());
        }
        if s.on_fail == OnFail::Goto && s.fail_to.is_none() {
            out.push("«Si falla» sin destino: la secuencia termina".into());
        }
        if s.on_fail == OnFail::Retry && s.retries == 0 {
            out.push("Reintentar 0 veces es detener".into());
        }
        if s.next == Next::Following && i + 1 == self.steps.len() && s.kind.branches() {
            out.push("La rama «Sí» termina la secuencia".into());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::id::ElementId;
    use crate::sequence::{OnFail, Sequence, Step, StepAction, StepKind};
    use crate::test_support::project;

    #[test]
    fn issues_name_missing_equipment_and_dead_options() {
        let mut s = Step::new("p1", StepKind::Process, "Encender");
        s.actions.push(StepAction {
            equipment_id: ElementId::new("fantasma"),
            turn_on: true,
        });
        s.on_fail = OnFail::Retry;
        let seq = Sequence {
            id: ElementId::new("sq"),
            name: "x".into(),
            steps: vec![s],
            start: None,
        };
        let issues = seq.step_issues(0, &project());
        assert_eq!(issues.len(), 3, "{issues:?}");
        assert!(seq.step_issues(9, &project()).is_empty());
    }
}
