//! Esquema 18: un archivo de la versión 17 abre sin experimentos, y uno con un experimento y
//! su corrida se guarda y se vuelve a abrir igual.

use brew_core::ElementId;
use brew_core::experiment::{Experiment, ExperimentRun};

#[test]
fn version_17_opens_without_experiments_and_they_round_trip() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v17.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 17"));
    let Ok(mut p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(p.experiments.is_empty());
    let e = Experiment::new(ElementId::new("exp-001"), "Base");
    let run = ExperimentRun::new(
        ElementId::new("cor-001"),
        e.clone(),
        jiff::Timestamp::UNIX_EPOCH,
        "prueba",
        vec![(1, vec![Some(2.0), None]), (0, vec![Some(1.0), Some(3.0)])],
        false,
    );
    assert_eq!(
        run.values[0],
        vec![Some(1.0), Some(3.0)],
        "en orden de réplica"
    );
    assert_eq!(run.summary[0].n, 2);
    assert_eq!(run.summary[1].n, 1, "lo que no se midió no cuenta");
    p.experiments.list.push(e);
    p.experiments.record(run);
    let Ok(text) = brew_store::to_string(&p) else {
        panic!("no guarda")
    };
    let Ok(back) = brew_store::from_str(&text) else {
        panic!("no vuelve a abrir")
    };
    assert_eq!(back.experiments, p.experiments);
}
