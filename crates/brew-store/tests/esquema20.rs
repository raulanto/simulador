//! Esquema 20: un archivo de la versión 19 abre con el historial por defecto (detalle 30 días,
//! minutos un año, horas sin límite) y un cambio se guarda y vuelve igual.

#[test]
fn version_19_opens_with_default_history_settings() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v19.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 19"));
    let Ok(mut p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    let h = &p.settings.history;
    assert_eq!((h.detail_days, h.minute_days, h.hour_days), (30, 365, 0));
    p.settings.history.detail_days = 7;
    let Ok(text) = brew_store::to_string(&p) else {
        panic!("no guarda")
    };
    let Ok(back) = brew_store::from_str(&text) else {
        panic!("no vuelve a abrir")
    };
    assert_eq!(back, p);
}
