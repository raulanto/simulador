//! Experimentos (ADR 0007): alta, cambio y baja de su definición, y registro de una corrida.
//! Cada edición guarda el bloque antes y después, con deshacer; no tocan el plano, así que se
//! permiten con una secuencia en marcha.

use super::Edit;
use crate::command::{CommandError, EditCommand};
use crate::experiment::problems;
use crate::project::Project;

pub(super) fn plan_experiments(
    command: &EditCommand,
    p: &Project,
) -> Option<Result<Edit, CommandError>> {
    let mut ex = p.experiments.clone();
    let label = match command {
        EditCommand::SetExperiment { experiment } => {
            let why = problems(p, experiment);
            if !why.is_empty() {
                return Some(Err(CommandError::InvalidParameter(why.join("; "))));
            }
            match ex.list.iter().position(|e| e.id == experiment.id) {
                Some(i) => ex.list[i] = (**experiment).clone(),
                None => ex.list.push((**experiment).clone()),
            }
            format!("Experimento «{}» guardado", experiment.name)
        }
        EditCommand::RemoveExperiment { experiment_id } => {
            let Some(i) = ex.list.iter().position(|e| &e.id == experiment_id) else {
                return Some(Err(CommandError::InvalidParameter(format!(
                    "no hay experimento {experiment_id}"
                ))));
            };
            let gone = ex.list.remove(i);
            // Sus corridas quedan: son historial.
            format!("Experimento «{}» quitado", gone.name)
        }
        EditCommand::RecordExperimentRun { run } => {
            let text = format!(
                "Corrida de «{}»: {} réplicas{}",
                run.experiment.name,
                run.values.len(),
                if run.cancelled { " (cancelada)" } else { "" }
            );
            ex.record((**run).clone());
            text
        }
        _ => return None,
    };
    Some(Ok(Edit::Experiments {
        label,
        from: Box::new(p.experiments.clone()),
        to: Box::new(ex),
    }))
}
