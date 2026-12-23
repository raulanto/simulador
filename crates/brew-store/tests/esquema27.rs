//! Esquema 27: un archivo de la versión 26 abre sin red de transporte y se guarda igual.

fn dir() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn version_26_opens_without_transport() {
    let json = std::fs::read_to_string(dir().join("tests/fixtures/plantilla-v26.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 26"));
    assert!(!json.contains("\"transport\""));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(p.transport.is_empty());
    assert_eq!(p.schema, brew_core::SCHEMA_VERSION);
    let Ok(again) = brew_store::to_string(&p) else {
        panic!("no guarda")
    };
    assert!(!again.contains("\"transport\""));
}

/// HERMS trae su red de ejemplo: las compras llegan al andén y el patín las lleva al almacén;
/// sin red llegan igual, solo que al instante. La misma semilla da lo mismo.
#[test]
fn herms_receipts_travel_and_without_network_arrive_at_once() {
    let Ok(project) = brew_store::load(dir().join("../../projects/plantilla-herms.brew.json"))
    else {
        panic!("no abre")
    };
    assert_eq!(
        brew_core::transport::problems(&project, &project.transport),
        Vec::<String>::new()
    );
    let run = |p: brew_core::Project| {
        let t0 = jiff::Timestamp::UNIX_EPOCH;
        let Ok(mut plant) = brew_core::Plant::new(p, t0) else {
            panic!("planta")
        };
        for _ in 0..(5 * 24 * 60) {
            plant.tick(60.0, Default::default(), t0);
        }
        plant
    };
    let with = run(project.clone());
    let received =
        |p: &brew_core::Plant| p.supply().orders.iter().filter(|o| o.lot.is_some()).count();
    assert!(received(&with) > 0);
    let t = with.transport();
    assert_eq!(t.delivered as usize, received(&with));
    let r = brew_core::stats::report(&with, None);
    assert!(r.value("trn/mc-1/viajes").unwrap_or(0.0) > 0.0);
    assert!(r.value("trn/flota/distancia_km").unwrap_or(0.0) > 0.0);
    assert_eq!(t, run(project.clone()).transport());
    let mut plain = project;
    plain.transport = Default::default();
    let without = run(plain);
    assert!(without.transport().jobs.is_empty());
    assert_eq!(received(&without), received(&with));
}
