//! Ruta más corta por la red (Dijkstra, sin dependencias).

use std::collections::BTreeMap;

use super::Transport;
use crate::id::ElementId;

/// Una ruta: los segmentos en orden con su sentido (`true` = de `from` a `to`) y el largo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Route {
    pub nodes: Vec<ElementId>,
    /// Índice del segmento en `Transport::segments`.
    pub segments: Vec<usize>,
    pub length_m: f64,
}

/// La ruta más corta de `from` a `to`; `None` si no hay camino.
pub fn shortest(t: &Transport, from: &ElementId, to: &ElementId) -> Option<Route> {
    if from == to {
        return t.node(from).map(|_| Route {
            nodes: vec![from.clone()],
            ..Route::default()
        });
    }
    let mut dist: BTreeMap<&ElementId, f64> = BTreeMap::new();
    let mut prev: BTreeMap<&ElementId, (&ElementId, usize)> = BTreeMap::new();
    let mut done: Vec<&ElementId> = Vec::new();
    dist.insert(from, 0.0);
    loop {
        // Pocos nodos: buscar el menor a mano basta y no pide un montículo.
        let (&at, &d) = dist
            .iter()
            .filter(|(n, _)| !done.contains(n))
            .min_by(|a, b| a.1.total_cmp(b.1))?;
        if at == to {
            break;
        }
        done.push(at);
        for (i, s) in t.segments.iter().enumerate() {
            let next = if &s.from == at {
                &s.to
            } else if &s.to == at && !s.one_way {
                &s.from
            } else {
                continue;
            };
            let nd = d + t.length_m(s);
            if dist.get(next).is_none_or(|&old| nd < old) {
                dist.insert(next, nd);
                prev.insert(next, (at, i));
            }
        }
    }
    let mut nodes = vec![to.clone()];
    let mut segments = Vec::new();
    let mut at = to;
    while let Some(&(p, i)) = prev.get(at) {
        segments.push(i);
        nodes.push(p.clone());
        at = p;
    }
    nodes.reverse();
    segments.reverse();
    Some(Route {
        length_m: dist.get(to).copied().unwrap_or(0.0),
        nodes,
        segments,
    })
}
