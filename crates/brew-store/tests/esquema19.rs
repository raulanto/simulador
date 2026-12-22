//! Esquema 19: un archivo de la versión 18 abre con la clase de tiempo de cada paso tomada de
//! su tipo, y una clase elegida y unas llegadas sorteadas se guardan y vuelven igual.

use brew_core::sequence::{Distribution, ValueClass};

#[test]
fn version_18_opens_with_default_classes_and_choices_round_trip() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v18.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 18"));
    let Ok(mut p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    let Some(step) = p.sequences.first_mut().and_then(|s| s.steps.first_mut()) else {
        panic!("la plantilla trae secuencias")
    };
    assert!(step.params.value.is_none());
    assert_eq!(step.value_class(), ValueClass::default_for(step.kind));
    step.params.value = Some(ValueClass::Transfer);
    step.params.interarrival = Some(Distribution::Exponential { mean: 30.0 });
    let Ok(text) = brew_store::to_string(&p) else {
        panic!("no guarda")
    };
    let Ok(back) = brew_store::from_str(&text) else {
        panic!("no vuelve a abrir")
    };
    assert_eq!(back, p);
}
