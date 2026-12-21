//! Esquema 14: un archivo de la versión 13 abre con las etapas E0 a E9 de la cervecería como
//! datos, con las mismas condiciones por etapa, y sin perder nada más.

use brew_core::Stage;

#[test]
fn version_13_gets_the_brewing_stages_with_their_conditions() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v13.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 13"));
    let old: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    assert_eq!(p.stage_defs, brew_core::brewing_stages());
    assert_eq!(p.stage_text(Stage(3)), "E3 · Recirculado y lavado");
    let olds = old["stages"].as_array().cloned().unwrap_or_default();
    assert_eq!(p.stages.len(), olds.len());
    assert_eq!(p.stages[1].stage, Stage::E1WaterHeating);
    assert_eq!(
        p.sensors.len(),
        old["sensors"].as_array().map_or(0, Vec::len)
    );
}

#[test]
fn version_13_gets_a_main_warehouse_with_the_old_places() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v13.brew.json"))
        .unwrap_or_default();
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    let inv = &p.inventory;
    assert_eq!(inv.warehouses.len(), 1);
    assert_eq!(inv.warehouses[0].name, "Almacén principal");
    assert_eq!(inv.warehouses[0].locations[0].code, "Recepción");
    for l in &inv.lots {
        assert!(inv.find_location(&l.location).is_some(), "{}", l.location);
    }
    assert!(
        inv.find_location("Jaula de cuarentena").is_some(),
        "la de un paso de recepción"
    );
}

#[test]
fn version_13_turns_the_fixed_material_kinds_into_classes() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v13.brew.json"))
        .unwrap_or_default();
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    let inv = &p.inventory;
    assert_eq!(inv.classes.len(), brew_core::MaterialKind::ALL.len());
    for m in &inv.materials {
        let c = inv.class_of(&m.id);
        assert!(
            c.is_some_and(|c| c.model == m.kind && c.unit == m.unit),
            "{}",
            m.code
        );
        assert!(c.is_some_and(|c| c.requires_lot && !c.requires_expiry && c.policy.is_none()));
    }
}
