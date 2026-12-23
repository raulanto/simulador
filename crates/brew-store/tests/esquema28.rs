//! Esquema 28: un archivo de la versión 27 abre igual (sin nodos Transport), y en HERMS la
//! malta va del almacén a molienda en un solo viaje del patín (tres sacos, *picking*).

use brew_core::sequence::StepKind;
use brew_core::{Command, Plant, UserId};

fn dir() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn version_27_opens_without_transport_steps() {
    let json = std::fs::read_to_string(dir().join("tests/fixtures/plantilla-v27.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 27"));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert_eq!(p.schema, brew_core::SCHEMA_VERSION);
    let transport = |p: &brew_core::Project| {
        p.sequences
            .iter()
            .flat_map(|s| &s.steps)
            .filter(|s| s.kind == StepKind::Transport)
            .count()
    };
    assert_eq!(transport(&p), 0);
    let Ok(again) = brew_store::to_string(&p) else {
        panic!("no guarda")
    };
    assert!(!again.contains("from_node"));
}

#[test]
fn herms_carries_malt_to_the_mill_in_one_trip() {
    let Ok(p) = brew_store::load(dir().join("../../projects/plantilla-herms.brew.json")) else {
        panic!("no abre")
    };
    let seq = brew_core::ElementId::new("sq-malta-molienda");
    let Some(s) = p.sequence(&seq) else {
        panic!("sin la secuencia")
    };
    let Some(go) = s.steps.iter().position(|s| s.kind == StepKind::Transport) else {
        panic!("sin nodo Transport")
    };
    assert_eq!(s.step_issues(go, &p), Vec::<String>::new());
    let t0 = jiff::Timestamp::UNIX_EPOCH;
    let mut plant = Plant::new(p, t0).unwrap_or_else(|e| panic!("{e}"));
    let start = Command::StartSequence {
        sequence_id: seq.clone(),
    };
    if let Err(e) = plant.execute(start, UserId("supervisor".into()), t0) {
        panic!("{e}")
    }
    for _ in 0..600 {
        plant.tick(1.0, Default::default(), t0);
    }
    let r = brew_core::stats::report(&plant, Some(&seq));
    assert_eq!(r.value("paso/d1/entradas"), Some(1.0), "{r:?}");
    assert_eq!(r.value("trn/flota/cargas_por_viaje"), Some(3.0));
    assert_eq!(r.value("trn/flota/viajes_ahorrados"), Some(2.0));
    assert!(r.value("paso/t1/proceso").unwrap_or(0.0) > 0.0);
}
