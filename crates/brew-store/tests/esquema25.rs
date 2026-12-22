//! Esquema 25: un archivo de la versión 24 abre sin inventario y compras; la plantilla HERMS
//! trae políticas, términos de proveedores y demanda de clientes que compran y reciben solos.

use brew_core::Plant;

fn dir() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn version_24_opens_without_purchasing() {
    let json = std::fs::read_to_string(dir().join("tests/fixtures/plantilla-v24.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 24"));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(p.supply.is_empty());
    assert_eq!(p.schema, brew_core::SCHEMA_VERSION);
}

#[test]
fn herms_orders_receives_and_serves_customers() {
    let Ok(project) = brew_store::load(dir().join("../../projects/plantilla-herms.brew.json"))
    else {
        panic!("no abre")
    };
    assert_eq!(
        brew_core::supply::problems(&project, &project.supply),
        Vec::<String>::new()
    );
    let t0 = jiff::Timestamp::UNIX_EPOCH;
    let Ok(mut plant) = Plant::new(project, t0) else {
        panic!("planta")
    };
    for _ in 0..(10 * 24 * 60) {
        plant.tick(60.0, Default::default(), t0);
    }
    let s = plant.supply();
    assert!(!s.orders.is_empty());
    assert!(
        s.orders.iter().all(|o| o.refused.is_none()),
        "{:?}",
        s.orders
    );
    assert!(s.orders.iter().any(|o| o.lot.is_some()));
    // Sin cerveza envasada todavía, los pedidos de clientes quedan pendientes.
    let pale = s
        .material(&brew_core::ElementId::new("pale-355"))
        .cloned()
        .unwrap_or_default();
    assert!(pale.demanded > 0.0 && pale.backlog > 0.0 && pale.stockouts >= 1);
    let r = brew_core::stats::report(&plant, None);
    assert!(r.value("inv/tapa-26/fill_rate").is_some());
    assert!(r.value("inv/pale-355/pendiente").unwrap_or(0.0) > 0.0);
}
