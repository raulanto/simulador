//! Esquema 17: un archivo de la versión 16 abre sin capa eléctrica y con sus resistencias
//! ancladas; la plantilla HERMS trae su capa eléctrica (240 V, tablero, SSR por resistencia y
//! protección por bomba) sin problemas.

use brew_core::electrical::{load, problems};
use brew_core::equipment::EquipmentKind;

fn open(path: &str) -> brew_core::Project {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join(path)).unwrap_or_default();
    match brew_store::from_str(&json) {
        Ok(p) => p,
        Err(e) => panic!("{path}: {e}"),
    }
}

#[test]
fn version_16_opens_without_electrical_layer_and_with_heaters_anchored() {
    let p = open("tests/fixtures/plantilla-v16.brew.json");
    assert!(p.electrical.is_empty());
    for e in p
        .equipment
        .iter()
        .filter(|e| e.kind == EquipmentKind::Heater)
    {
        assert!(e.mounted_on.is_some(), "{}", e.tag);
    }
    assert!(problems(&p).is_empty());
}

#[test]
fn the_herms_template_powers_every_load_without_problems() {
    let p = open("../../projects/plantilla-herms.brew.json");
    let el = &p.electrical;
    assert_eq!(el.supplies.first().map(|s| s.voltage_v), Some(240.0));
    for e in p
        .equipment
        .iter()
        .filter(|e| e.power_w.is_some_and(|w| w > 0.0))
    {
        assert!(el.circuit_of(&e.id).is_some(), "{} sin circuito", e.tag);
    }
    let found = problems(&p);
    assert!(found.is_empty(), "{found:?}");
    let q1 = el.circuits.iter().find(|c| c.tag == "-Q1");
    let l = q1.map(|c| load(&p, c, false));
    assert!(l.is_some_and(|l| l.current_a > 20.0 && l.current_a < 25.0));
}
