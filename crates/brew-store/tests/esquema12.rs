//! Esquema 12: las tuberías de la versión 11 reciben su especificación (servicio, clase, DN y
//! número) y el proyecto las clases base, sin perder nada más.

use brew_core::piping::Service;

#[test]
fn version_11_lines_get_a_spec_and_nothing_is_lost() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v11.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 11"));
    let old: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    let olds = old["connections"].as_array().cloned().unwrap_or_default();
    assert_eq!(p.connections.len(), olds.len());
    for (c, o) in p.connections.iter().zip(&olds) {
        assert_eq!(c.id.0, o["id"].as_str().unwrap_or_default());
        assert_eq!(
            c.from.port_id,
            o["from"]["port_id"].as_str().unwrap_or_default()
        );
        assert!(c.spec.is_some(), "{} sin especificación", c.id);
    }
    assert_eq!(p.pipe_classes.len(), 5);
    let service = |id: &str| {
        p.connections
            .iter()
            .find(|c| c.id.0 == id)
            .and_then(|c| c.spec.as_ref())
            .map(|s| s.service)
    };
    // La toma de agua llena la olla de licor caliente; de la bomba sale mosto.
    assert_eq!(service("l-001"), Some(Service::Water));
    assert_eq!(service("l-003"), Some(Service::Wort));
    assert!(
        p.designation(&p.connections[0])
            .is_some_and(|d| d.starts_with("DN"))
    );
    assert_eq!(
        p.sensors.len(),
        old["sensors"].as_array().map_or(0, Vec::len)
    );
}
