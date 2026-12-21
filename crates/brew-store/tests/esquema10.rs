//! Esquema 10: los umbrales de la versión 9 pasan a alarmas ISA-18.2 sin pérdidas.

use brew_core::{Limit, Priority};

fn fixture() -> (serde_json::Value, String) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v9.brew.json"))
        .unwrap_or_default();
    (serde_json::from_str(&json).unwrap_or_default(), json)
}

#[test]
fn version_9_thresholds_become_alarms_and_nothing_else_changes() {
    let (old, json) = fixture();
    assert!(json.contains("\"schema\": 9") && json.contains("\"thresholds\""));
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    let olds = old["sensors"].as_array().cloned().unwrap_or_default();
    assert_eq!(p.sensors.len(), olds.len());
    for (s, o) in p.sensors.iter().zip(&olds) {
        let thresholds = o["thresholds"].as_array().cloned().unwrap_or_default();
        assert_eq!(s.alarms.len(), thresholds.len(), "{}", s.tag);
        for t in &thresholds {
            let value = t["value"].as_f64().unwrap_or(f64::NAN);
            let above = t["comparison"] == "Above";
            let a = s
                .alarms
                .iter()
                .find(|a| a.value == value && a.limit.is_high() == above);
            assert!(a.is_some(), "{} perdió el umbral {value}", s.tag);
            let critical = t["severity"] == "Critical";
            assert_eq!(a.map(|a| a.priority == Priority::High), Some(critical));
        }
        assert_eq!(s.tag, o["tag"].as_str().unwrap_or_default());
        assert_eq!(s.range.max, o["range"]["max"].as_f64().unwrap_or(f64::NAN));
    }
    // TT-101 tenía advertencia en 80 y crítico en 100 (o los que tenga): H por debajo de HH.
    for s in &p.sensors {
        let h = s
            .alarms
            .iter()
            .find(|a| a.limit == Limit::High)
            .map(|a| a.value);
        let hh = s
            .alarms
            .iter()
            .find(|a| a.limit == Limit::HighHigh)
            .map(|a| a.value);
        if let (Some(h), Some(hh)) = (h, hh) {
            assert!(h < hh, "{}", s.tag);
        }
    }
    assert_eq!(
        p.equipment.len(),
        old["equipment"].as_array().map_or(0, Vec::len)
    );
    assert_eq!(
        p.interlocks.len(),
        old["interlocks"].as_array().map_or(0, Vec::len)
    );
    assert!(
        p.instruments.iter().any(|i| i.id.0 == "inst-ph"),
        "recibe los de análisis"
    );
}

#[test]
fn herms_template_has_analysis_sensors_on_fermenter_and_bright_tank() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("../../projects/plantilla-herms.brew.json"))
        .unwrap_or_default();
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("la plantilla no carga");
    };
    let on = |tag: &str| {
        p.sensors
            .iter()
            .find(|s| s.tag == tag)
            .map(|s| s.equipment_id.0.clone())
    };
    assert_eq!(on("AT-201").as_deref(), Some("fv-201"));
    assert_eq!(on("AT-202").as_deref(), Some("fv-201"));
    assert_eq!(on("AT-301").as_deref(), Some("bt-301"));
}
