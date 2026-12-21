//! Esquema 16: un archivo de la versión 15 abre con todos sus equipos sin girar ni espejar, y
//! las tuberías siguen saliendo por la derecha y entrando por la izquierda.

use brew_core::piping::route;
use brew_core::style::orient::{Side, port_side};

#[test]
fn version_15_opens_unturned() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v15.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 15"));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(!p.equipment.is_empty());
    for e in &p.equipment {
        assert_eq!(
            (e.style.rotation, e.style.mirrored),
            (0, false),
            "{}",
            e.tag
        );
        assert_eq!(
            port_side(e.style.rotation, e.style.mirrored, true),
            Side::Right
        );
    }
    for c in &p.connections {
        let (Some(pts), Some(from)) = (route::points(&p, c), p.equipment(&c.from.element_id))
        else {
            continue;
        };
        assert_eq!(pts[0].x, from.position.x + from.size.width, "{}", c.id);
    }
}
