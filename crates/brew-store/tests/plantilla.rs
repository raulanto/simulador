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
