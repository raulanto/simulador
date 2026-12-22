//! Esquema 21: un archivo de la versión 20 abre sin variables ni hojas, y las fórmulas se
//! guardan y vuelven iguales.

use brew_core::ElementId;
use brew_core::formula::{Formula, Spreadsheet};

#[test]
fn version_20_opens_and_formulas_round_trip() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v20.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 20"));
    let Ok(mut p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(p.formulas.is_empty());
    let mut f = Formula::new(ElementId::new("var-001"), "delta", "=TAG(\"TT-101\")-65");
    f.unit = "°C".into();
    f.kpi = true;
    p.formulas.variables.push(f);
    let mut s = Spreadsheet::new(ElementId::new("hoja-001"), "Costos");
    s.set(0, 0, "=delta*2");
    p.formulas.sheets.push(s);
    let Ok(text) = brew_store::to_string(&p) else {
        panic!("no guarda")
    };
    let Ok(back) = brew_store::from_str(&text) else {
        panic!("no vuelve a abrir")
    };
    assert_eq!(back, p);
}
