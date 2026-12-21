//! Esquema 15: un archivo de la versión 14 abre con un área «100 – General» que encierra todos
//! sus equipos, sin renumerar nada, y con la hoja por defecto.

#[test]
fn version_14_gets_a_general_area_around_everything() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v14.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 14"));
    let old: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    let areas = &p.drawing.areas;
    assert_eq!(areas.len(), 1);
    assert_eq!(areas[0].title(), "100 – General");
    for (e, o) in p
        .equipment
        .iter()
        .zip(old["equipment"].as_array().into_iter().flatten())
    {
        assert_eq!(
            e.tag,
            o["tag"].as_str().unwrap_or_default(),
            "no se renumera"
        );
        assert_eq!(p.area_of(e).map(|a| a.code.as_str()), Some("100"));
    }
    assert!(!p.drawing.sheet.show);
    assert!(p.drawing.signals.is_empty());
}

#[test]
fn empty_project_gets_no_area() {
    let json = r#"{"schema":14,"name":"x","mode":"Test","equipment":[],"sensors":[],"connections":[],"interlocks":[],"stages":[],"sequences":[]}"#;
    let p = brew_store::from_str(json);
    assert!(p.is_ok(), "{p:?}");
    assert!(p.is_ok_and(|p| p.drawing.areas.is_empty()));
}
