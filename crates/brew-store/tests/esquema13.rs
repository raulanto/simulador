//! Esquema 13: un archivo de la versión 12 abre con la simulación por defecto en cada sensor
//! (lee la planta, sin red ni perfil) y sin perder sensores ni sus parámetros.

#[test]
fn version_12_sensors_keep_their_params_and_read_the_plant() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v12.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 12"));
    let old: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    let olds = old["sensors"].as_array().cloned().unwrap_or_default();
    assert_eq!(p.sensors.len(), olds.len());
    for (s, o) in p.sensors.iter().zip(&olds) {
        assert_eq!(s.tag, o["tag"].as_str().unwrap_or_default());
        assert_eq!(Some(s.period_s), o["period_s"].as_f64());
        assert!(s.sim.is_default(), "{}", s.tag);
    }
    assert_eq!(p.schema, brew_core::SCHEMA_VERSION);
}
