//! Experimentos sobre la plantilla HERMS (ADR 0007): la misma semilla base repite los mismos
//! valores, réplicas distintas dan valores distintos y cancelar deja de correr.

use std::sync::atomic::AtomicBool;
use std::sync::mpsc;

use brew_core::ElementId;
use brew_core::experiment::{Experiment, ExperimentRun, ResponseKind};
use brew_io::experiment::{Update, run_experiment, workers};

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../projects/plantilla-herms.brew.json"
);

fn setup() -> (brew_core::Project, Experiment) {
    let project = match brew_store::load(TEMPLATE) {
        Ok(p) => p,
        Err(e) => panic!("la plantilla no carga: {e}"),
    };
    let sensor = project.sensors[0].id.clone();
    let mut e = Experiment::new(ElementId::new("exp-001"), "Prueba");
    e.replications = 4;
    e.duration_s = 300.0;
    e.warmup_s = 60.0;
    e.start_sequence = project.sequences.first().map(|s| s.id.clone());
    e.responses = vec![
        ResponseKind::SensorMean { sensor_id: sensor },
        ResponseKind::EnergyKwh,
        ResponseKind::StageReached,
    ];
    (project, e)
}

fn collect(project: &brew_core::Project, e: &Experiment, cancel: bool) -> (Vec<Update>, bool) {
    let (tx, rx) = mpsc::channel();
    let stop = AtomicBool::new(cancel);
    run_experiment(project, e, workers(e.replications), &stop, &tx);
    drop(tx);
    let all: Vec<Update> = rx.iter().collect();
    let cancelled = matches!(all.last(), Some(Update::Finished { cancelled: true }));
    (all, cancelled)
}

fn run(project: &brew_core::Project, e: &Experiment) -> ExperimentRun {
    let (all, _) = collect(project, e, false);
    let replicas = all
        .into_iter()
        .filter_map(|u| match u {
            Update::Replica { k, values } => Some((k, values)),
            Update::Failed { k, reason } => panic!("réplica {k}: {reason}"),
            Update::Finished { .. } => None,
        })
        .collect();
    ExperimentRun::new(
        ElementId::new("cor-001"),
        e.clone(),
        jiff::Timestamp::UNIX_EPOCH,
        "prueba",
        replicas,
        false,
    )
}

#[test]
fn same_base_seed_repeats_and_replicas_differ() {
    let (project, e) = setup();
    let a = run(&project, &e);
    let b = run(&project, &e);
    assert_eq!(a.values.len(), 4);
    assert_eq!(a.values, b.values, "misma semilla base, mismos valores");
    let means: Vec<f64> = a.values.iter().filter_map(|r| r[0]).collect();
    assert_eq!(means.len(), 4, "el sensor se leyó en cada réplica");
    assert!(
        means.windows(2).any(|w| w[0] != w[1]),
        "cada réplica con su semilla: {means:?}"
    );
    assert!(a.summary[0].sd > 0.0);
    let mut other = e.clone();
    other.base_seed = 99;
    assert_ne!(
        run(&project, &other).values,
        a.values,
        "otra semilla base, otros valores"
    );
}

#[test]
fn cancelling_runs_nothing_and_says_so() {
    let (project, e) = setup();
    let (all, cancelled) = collect(&project, &e, true);
    assert!(cancelled);
    assert_eq!(all.len(), 1, "solo el aviso de fin: {all:?}");
}
