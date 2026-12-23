//! Esquema 26: un archivo de la versión 25 abre con la bitácora en memoria acotada a 5 000
//! eventos.

fn dir() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn version_25_opens_with_the_default_log_window() {
    let json = std::fs::read_to_string(dir().join("tests/fixtures/plantilla-v25.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 25"));
    assert!(!json.contains("log_window"));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert_eq!(p.settings.history.log_window, 5_000);
    assert_eq!(p.schema, brew_core::SCHEMA_VERSION);
}
