//! Experimentos como edición del proyecto: guardar, validar, registrar corridas aunque corra
//! una secuencia, deshacer y el tope de corridas guardadas.

use super::run_tests::*;
use super::*;
use crate::command::EditCommand;
use crate::experiment::{Experiment, ExperimentRun, RUNS_KEPT, ResponseKind};
use crate::sequence::OnFail;

fn edit(p: &mut Plant, c: EditCommand) -> Result<(), CommandError> {
    run(p, Command::Edit(c))
}

fn corrida(e: &Experiment, n: usize) -> ExperimentRun {
    ExperimentRun::new(
        ElementId::new(format!("cor-{n:03}")),
        e.clone(),
        Timestamp::UNIX_EPOCH,
        "prueba",
        vec![(0, vec![Some(n as f64), Some(1.0)])],
        false,
    )
}

#[test]
fn experiments_are_saved_checked_recorded_and_undone() {
    let mut p = plant_with(vec![heat_sequence(OnFail::Stop)], vec![]);
    let mut e = Experiment::new(id("exp-001"), "Base");
    e.responses.push(ResponseKind::SensorMean {
        sensor_id: id("no-existe"),
    });
    let bad = edit(
        &mut p,
        EditCommand::SetExperiment {
            experiment: Box::new(e.clone()),
        },
    );
    assert!(matches!(bad, Err(CommandError::InvalidParameter(m)) if m.contains("no-existe")));
    e.responses.pop();
    let set = EditCommand::SetExperiment {
        experiment: Box::new(e.clone()),
    };
    assert_eq!(edit(&mut p, set), Ok(()));
    assert_eq!(p.project.experiments.list.len(), 1);
    // Con una secuencia en marcha el plano no se edita, pero una corrida sí se guarda.
    tick(&mut p, 20.0);
    start(&mut p);
    let record = |n| EditCommand::RecordExperimentRun {
        run: Box::new(corrida(&e, n)),
    };
    assert_eq!(edit(&mut p, record(1)), Ok(()));
    assert_eq!(p.project.experiments.runs.len(), 1);
    // Deshacer sí espera a que la secuencia pare (deshace cualquier cosa).
    assert_eq!(run(&mut p, Command::AbortSequence), Ok(()));
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert!(
        p.project.experiments.runs.is_empty(),
        "deshacer quita la corrida"
    );
    for n in 0..RUNS_KEPT + 3 {
        assert_eq!(edit(&mut p, record(n)), Ok(()));
    }
    let kept = &p.project.experiments.runs;
    assert_eq!(kept.len(), RUNS_KEPT, "solo las últimas");
    assert_eq!(kept[0].values[0][0], Some(3.0), "se fueron las más viejas");
    let remove = EditCommand::RemoveExperiment {
        experiment_id: id("exp-001"),
    };
    assert_eq!(edit(&mut p, remove), Ok(()));
    assert!(p.project.experiments.list.is_empty());
    assert_eq!(
        p.project.experiments.runs.len(),
        RUNS_KEPT,
        "las corridas quedan"
    );
    assert!(
        kinds(&p)
            .iter()
            .any(|k| matches!(k, EventKind::ExperimentsChanged { .. }))
    );
}
