//! Red de ejemplo para las pruebas: un muelle, un cruce y un almacén.
//!
//! ```text
//! muelle (0,0) ── 30 m ── cruce (30,0) ── 40 m ── almacen (30,40)
//!       └──────────────── 60 m, un carril ─────────────┘
//! ```

use super::*;

pub(crate) fn node(id: &str, x_m: f64, y_m: f64) -> Node {
    Node {
        id: ElementId::new(id),
        name: id.into(),
        x_mm: x_m * 1000.0,
        y_mm: y_m * 1000.0,
    }
}

pub(crate) fn segment(id: &str, from: &str, to: &str) -> Segment {
    Segment {
        id: ElementId::new(id),
        from: ElementId::new(from),
        to: ElementId::new(to),
        one_way: false,
        single_lane: false,
        length_m: None,
    }
}

pub(crate) fn network() -> Transport {
    let mut long = segment("s-3", "muelle", "almacen");
    long.length_m = Some(60.0);
    Transport {
        nodes: vec![
            node("muelle", 0.0, 0.0),
            node("cruce", 30.0, 0.0),
            node("almacen", 30.0, 40.0),
        ],
        segments: vec![
            segment("s-1", "muelle", "cruce"),
            segment("s-2", "cruce", "almacen"),
            long,
        ],
        ..Default::default()
    }
}

#[test]
fn shortest_route_with_known_lengths() {
    let t = network();
    let id = ElementId::new;
    let Some(r) = shortest(&t, &id("muelle"), &id("almacen")) else {
        panic!("sin ruta")
    };
    // El atajo de 60 m gana a 30 + 40 = 70 m.
    assert_eq!((r.length_m, r.segments.clone()), (60.0, vec![2]));
    let mut slow = t.clone();
    slow.segments[2].length_m = Some(80.0);
    let Some(r) = shortest(&slow, &id("muelle"), &id("almacen")) else {
        panic!("sin ruta")
    };
    assert_eq!(r.length_m, 70.0);
    assert_eq!(r.nodes, vec![id("muelle"), id("cruce"), id("almacen")]);
    slow.segments[1].one_way = true;
    slow.segments[1].from = id("almacen");
    slow.segments[1].to = id("cruce");
    assert_eq!(
        shortest(&slow, &id("muelle"), &id("almacen")).map(|r| r.length_m),
        Some(80.0)
    );
    assert!(shortest(&t, &id("muelle"), &id("nada")).is_none());
}
