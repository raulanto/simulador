//! La plantilla HERMS carga, se valida y sobrevive a guardar y cargar.

use brew_core::{ElementId, Project};
use brew_store::{StoreError, from_str, load, save};

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../projects/plantilla-herms.brew.json"
);

fn template() -> Project {
    match load(TEMPLATE) {
        Ok(p) => p,
        Err(e) => panic!("la plantilla no carga: {e}"),
    }
}

#[test]
fn template_has_the_herms_plant() {
    let p = template();
    for tag in [
        "TK-101", "TK-102", "TK-103", "HX-104", "FV-201", "BT-301", "P-101", "P-102", "P-104",
        "P-202", "EH-101", "EH-103", "EF-103", "DS-103", "CH-200", "XV-100", "XV-104", "XV-201",
        "XV-301", "XV-302",
    ] {
        assert!(p.equipment.iter().any(|e| e.tag == tag), "falta {tag}");
    }
    assert!(!p.sensors.is_empty());
    assert!(!p.connections.is_empty());
}

#[test]
fn save_and_load_round_trip() {
    let p = template();
    let path = std::env::temp_dir().join(format!("brew-store-{}.brew.json", std::process::id()));
    let saved = save(&path, &p);
    let back = load(&path);
    let _ = std::fs::remove_file(&path);
    assert!(saved.is_ok());
    assert_eq!(back.ok(), Some(p));
}

#[test]
fn invalid_project_is_rejected_on_load() {
    let mut p = template();
    p.sensors[0].equipment_id = ElementId::new("fantasma");
    let json = serde_json::to_string(&p).unwrap_or_default();
    assert!(matches!(from_str(&json), Err(StoreError::Invalid(_))));
}

#[test]
fn version_1_file_loads_as_current_schema() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantilla-v1.brew.json");
    let json = std::fs::read_to_string(path).unwrap_or_default();
    assert!(json.contains("\"schema\": 1"));
    let project = brew_store::from_str(&json);
    assert!(project.is_ok(), "{project:?}");
    let project = project.ok();
    assert_eq!(
        project.as_ref().map(|p| p.schema),
        Some(brew_core::SCHEMA_VERSION)
    );
    assert_eq!(project.map(|p| p.equipment.len()), Some(20));
}

#[test]
fn version_2_file_loads_with_default_styles() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantilla-v2.brew.json");
    let json = std::fs::read_to_string(path).unwrap_or_default();
    assert!(json.contains("\"schema\": 2"));
    let project = brew_store::from_str(&json);
    assert!(project.is_ok(), "{project:?}");
    let project = project.ok();
    assert_eq!(
        project.as_ref().map(|p| p.schema),
        Some(brew_core::SCHEMA_VERSION)
    );
    let p = project.as_ref();
    assert!(p.is_some_and(|p| {
        p.equipment
            .iter()
            .all(|e| e.style == brew_core::Style::default() && e.constraints.is_none())
    }));
    assert!(p.is_some_and(|p| {
        p.connections
            .iter()
            .all(|c| c.style == brew_core::PipeStyle::default())
    }));
    assert!(p.is_some_and(|p| !p.sequences.is_empty()));
}

#[test]
fn version_3_file_gets_base_roles_and_an_empty_store() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantilla-v3.brew.json");
    let json = std::fs::read_to_string(path).unwrap_or_default();
    assert!(json.contains("\"schema\": 3"));
    let project = brew_store::from_str(&json);
    assert!(project.is_ok(), "{project:?}");
    let Ok(p) = project else { return };
    assert_eq!(p.schema, brew_core::SCHEMA_VERSION);
    let roles: Vec<&str> = p.roles.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(roles, ["Operador", "Supervisor", "Administrador"]);
    assert_eq!(p.users.len(), 3);
    assert!(p.inventory.lots.is_empty() && p.recipes.is_empty() && p.batches.is_empty());
}

#[test]
fn version_4_sequences_become_an_explicit_chain() {
    use brew_core::{Next, Sequence};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantilla-v4.brew.json");
    let json = std::fs::read_to_string(path).unwrap_or_default();
    assert!(json.contains("\"schema\": 4"));
    let project = brew_store::from_str(&json);
    assert!(project.is_ok(), "{project:?}");
    let Ok(p) = project else { return };
    let seq: &Sequence = &p.sequences[0];
    let ids: Vec<&str> = seq.steps.iter().map(|s| s.id.0.as_str()).collect();
    assert_eq!(ids[..3], ["p1", "p2", "p3"]);
    assert_eq!(seq.start.as_ref().map(|s| s.0.as_str()), Some("p1"));
    assert_eq!(seq.steps[0].next, Next::To(brew_core::ElementId::new("p2")));
    assert_eq!(seq.steps.last().map(|s| &s.next), Some(&Next::End));
    assert!(seq.steps.iter().all(|s| s.at.is_some()));
    // El recorrido es el mismo que el de la lista.
    let order: Vec<usize> =
        std::iter::successors(seq.start_index(), |i| seq.next_index(*i)).collect();
    assert_eq!(order, (0..seq.steps.len()).collect::<Vec<_>>());
}

#[test]
fn version_5_steps_take_flowchart_shapes() {
    use brew_core::StepKind;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantilla-v5.brew.json");
    let json = std::fs::read_to_string(path).unwrap_or_default();
    assert!(json.contains("\"schema\": 5") && json.contains("\"kind\": \"Action\""));
    let project = brew_store::from_str(&json);
    assert!(project.is_ok(), "{project:?}");
    let Ok(p) = project else { return };
    let seq = &p.sequences[0];
    assert!(seq.steps.iter().all(|s| s.kind == StepKind::Process));
    assert_eq!(seq.steps.len(), 9);
}

#[test]
fn reception_template_receives_inspects_and_files_real_lots() {
    use brew_core::{Command, ElementId, Plant, RunStatus, UserId};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../projects/plantilla-herms.brew.json");
    let Ok(project) = brew_store::load(path) else {
        panic!("plantilla")
    };
    let before = project.inventory.lots.len();
    let t0 = jiff::Timestamp::UNIX_EPOCH;
    let Ok(mut plant) = Plant::new(project, t0) else {
        panic!("planta")
    };
    let sup = UserId("supervisor".into());
    let start = Command::StartSequence {
        sequence_id: ElementId::new("sq-recepcion"),
    };
    assert!(plant.execute(start, sup.clone(), t0).is_ok());
    for _ in 0..4000 {
        if plant
            .run()
            .is_some_and(|r| r.status == RunStatus::WaitingOperator)
        {
            assert!(
                plant
                    .execute(Command::ContinueSequence, sup.clone(), t0)
                    .is_ok()
            );
        }
        plant.tick(1.0, Default::default(), t0);
    }
    assert_eq!(plant.run().map(|r| r.status), Some(RunStatus::Finished));
    let lots = &plant.project.inventory.lots[before..];
    assert_eq!(lots.len(), 3);
    let record = plant
        .run()
        .map_or(0.0, |r| r.stats.iter().map(|s| s.record).sum());
    assert!(record >= 1.0);
}

#[test]
fn version_6_file_gets_the_base_component_catalog() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantilla-v6.brew.json");
    let json = std::fs::read_to_string(path).unwrap_or_default();
    assert!(json.contains("\"schema\": 6") && !json.contains("\"catalog\""));
    let project = brew_store::from_str(&json);
    assert!(project.is_ok(), "{project:?}");
    let Ok(p) = project else { return };
    assert_eq!(p.catalog.len(), brew_core::catalog::base_catalog().len());
    for e in &p.equipment {
        let ty = p.component_of(e);
        assert_eq!(ty.map(|t| t.model), Some(e.kind), "{}", e.tag);
        assert!(
            e.tag
                .starts_with(&ty.map(|t| t.prefix.clone()).unwrap_or_default())
        );
    }
}

#[test]
fn version_7_brewery_keeps_everything_and_gets_default_settings() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v7.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 7") && !json.contains("\"settings\""));
    let old: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    assert_eq!(p.settings, brew_core::Settings::default());
    // Todo lo que tenía sigue igual: cada campo del archivo viejo, salvo el número de esquema.
    let new = serde_json::to_value(&p).unwrap_or_default();
    for (key, value) in old.as_object().into_iter().flatten() {
        if key != "schema" {
            assert!(keeps(&new[key], value), "cambió «{key}»");
        }
    }
}

/// `new` conserva todo lo de `old`: mismos valores; los objetos pueden traer campos de más.
/// Los umbrales del esquema 9 no se comparan aquí: pasan a alarmas (prueba en `esquema10.rs`).
/// Una lista de textos (los permisos de un rol) puede crecer: el esquema 11 agrega dos.
/// Una etapa por nombre (`"E2Mashing"`) pasa a su id (2) en el esquema 14.
fn keeps(new: &serde_json::Value, old: &serde_json::Value) -> bool {
    use serde_json::Value::{Array, Object};
    match (new, old) {
        (Object(n), Object(o)) => o
            .iter()
            .filter(|(k, _)| k.as_str() != "thresholds")
            .all(|(k, v)| n.get(k).is_some_and(|nv| keeps(nv, v))),
        (Array(n), Array(o)) if o.iter().all(serde_json::Value::is_string) && !o.is_empty() => {
            o.iter().all(|v| n.contains(v))
        }
        (Array(n), Array(o)) => n.len() == o.len() && n.iter().zip(o).all(|(a, b)| keeps(a, b)),
        (serde_json::Value::Number(_), serde_json::Value::String(_)) => {
            let stage =
                |v: &serde_json::Value| serde_json::from_value::<brew_core::Stage>(v.clone()).ok();
            stage(new).is_some() && stage(new) == stage(old)
        }
        _ => new == old,
    }
}

#[test]
fn version_8_brewery_keeps_everything_and_gets_its_instruments() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v8.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 8") && !json.contains("\"instruments\""));
    let old: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    let new = serde_json::to_value(&p).unwrap_or_default();
    for (key, value) in old.as_object().into_iter().flatten() {
        if key != "schema" {
            assert!(keeps(&new[key], value), "cambió «{key}»");
        }
    }
    assert_eq!(p.instruments, brew_core::catalog::base_instruments());
    for s in &p.sensors {
        let i = p.instrument_of(s);
        assert_eq!(i.map(|i| i.variable), Some(s.kind), "{}", s.tag);
        let letters = i.map(|i| i.letters()).unwrap_or_default();
        assert_eq!(brew_core::catalog::isa::tag_problem(&s.tag, &letters), None);
    }
    for t in &p.catalog {
        assert_eq!(
            t.design,
            brew_core::catalog::Design::typical(t.model),
            "{}",
            t.name
        );
    }
}
