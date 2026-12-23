//! Nodos y segmentos de la red de rutas.

use brew_core::transport::{Node, Segment, Transport};
use brew_core::{ElementId, Plant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::settings::{S, add};
use crate::app::PlantWindow;
use crate::views::doc_fields::{num, pick, remove, row, switch, text};

pub(super) fn nodes_of(t: &Transport) -> Vec<(String, String)> {
    t.nodes
        .iter()
        .map(|n| (n.id.0.clone(), format!("{} ({})", n.name, n.id)))
        .collect()
}

/// Un id libre con el prefijo, para nodos, segmentos, vehículos y bandas nuevos.
pub fn fresh(prefix: &str, taken: impl Fn(&str) -> bool) -> ElementId {
    let n = (1..)
        .find(|k| !taken(&format!("{prefix}-{k}")))
        .unwrap_or(1);
    ElementId::new(format!("{prefix}-{n}"))
}

/// Quita el nodo y todo lo que lo usa (segmentos, bandas y reglas); los vehículos que salían
/// de ahí pasan al primer nodo que quede.
pub(crate) fn remove_node(t: &mut Transport, id: &ElementId) {
    t.nodes.retain(|n| &n.id != id);
    t.segments.retain(|s| &s.from != id && &s.to != id);
    t.conveyors.retain(|c| &c.from != id && &c.to != id);
    let gone: Vec<ElementId> = t.conveyors.iter().map(|c| c.id.clone()).collect();
    t.moves.retain(|m| {
        &m.from != id && &m.to != id && m.conveyor.as_ref().is_none_or(|c| gone.contains(c))
    });
    let first = t.nodes.first().map(|n| n.id.clone());
    for v in &mut t.vehicles {
        if &v.home == id
            && let Some(f) = &first
        {
            v.home = f.clone();
        }
        if let Some(b) = &mut v.battery
            && &b.charger == id
            && let Some(f) = &first
        {
            b.charger = f.clone();
        }
    }
    if t.nodes.is_empty() {
        t.vehicles.clear();
    }
}

fn node_mut(t: &mut S, i: usize) -> Option<&mut Node> {
    t.nodes.get_mut(i)
}

fn seg_mut(t: &mut S, i: usize) -> Option<&mut Segment> {
    t.segments.get_mut(i)
}

pub(super) fn nodes(plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let t = &plant.project.transport;
    let new = add("trn-agregar-nodo", "Agregar nodo", can, this, |t| {
        let id = fresh("n", |k| t.node(&ElementId::new(k)).is_some());
        let x = t.nodes.last().map_or(0.0, |n| n.x_mm + 2000.0);
        t.nodes.push(Node {
            name: id.0.clone(),
            id,
            x_mm: x,
            y_mm: 0.0,
        });
    });
    let mut out = div().flex().flex_col();
    for (i, n) in t.nodes.iter().enumerate() {
        let mut r = row(cx)
            .child(div().text_sm().child(n.id.0.clone()))
            .child(text::<S>(
                format!("trn-n-name-{i}"),
                "Nombre",
                &n.name,
                this,
                move |t, v| {
                    if let Some(n) = node_mut(t, i) {
                        n.name = v;
                    }
                },
            ))
            .child(num::<S>(
                format!("trn-n-x-{i}"),
                "X",
                "m",
                "Posición en el plano.",
                n.x_mm / 1000.0,
                this,
                move |t, v| {
                    if let Some(n) = node_mut(t, i) {
                        n.x_mm = v * 1000.0;
                    }
                },
            ))
            .child(num::<S>(
                format!("trn-n-y-{i}"),
                "Y",
                "m",
                "",
                n.y_mm / 1000.0,
                this,
                move |t, v| {
                    if let Some(n) = node_mut(t, i) {
                        n.y_mm = v * 1000.0;
                    }
                },
            ));
        if can {
            let id = n.id.clone();
            r = r.child(remove::<S>(format!("trn-n-x-{i}-q"), this, move |t| {
                remove_node(t, &id)
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
}

pub(super) fn segments(
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let t = &plant.project.transport;
    let new = add(
        "trn-agregar-seg",
        "Agregar segmento",
        can && t.nodes.len() >= 2,
        this,
        |t| {
            let (Some(a), Some(b)) = (t.nodes.first(), t.nodes.get(1)) else {
                return;
            };
            let (from, to) = (a.id.clone(), b.id.clone());
            let id = fresh("s", |k| t.segments.iter().any(|s| s.id.0 == k));
            t.segments.push(Segment {
                id,
                from,
                to,
                one_way: false,
                single_lane: false,
                length_m: None,
            });
        },
    );
    let mut out = div().flex().flex_col();
    for (i, s) in t.segments.iter().enumerate() {
        let mut r = row(cx)
            .child(div().text_sm().child(s.id.0.clone()))
            .child(pick::<S>(
                format!("trn-s-a-{i}"),
                "De",
                nodes_of(t),
                &s.from.0,
                can,
                this,
                move |t, v| {
                    if let Some(s) = seg_mut(t, i) {
                        s.from = ElementId::new(v);
                    }
                },
            ))
            .child(pick::<S>(
                format!("trn-s-b-{i}"),
                "A",
                nodes_of(t),
                &s.to.0,
                can,
                this,
                move |t, v| {
                    if let Some(s) = seg_mut(t, i) {
                        s.to = ElementId::new(v);
                    }
                },
            ))
            .child(num::<S>(
                format!("trn-s-l-{i}"),
                "Largo",
                "m",
                "0: la distancia en línea recta entre los nodos.",
                s.length_m.unwrap_or(0.0),
                this,
                move |t, v| {
                    if let Some(s) = seg_mut(t, i) {
                        s.length_m = (v > 0.0).then_some(v);
                    }
                },
            ))
            .child(div().text_xs().child(format!("{:.1} m", t.length_m(s))))
            .child(switch::<S>(
                format!("trn-s-1-{i}"),
                "Un sentido",
                s.one_way,
                can,
                this,
                move |t, v| {
                    if let Some(s) = seg_mut(t, i) {
                        s.one_way = v;
                    }
                },
            ))
            .child(switch::<S>(
                format!("trn-s-c-{i}"),
                "Un carril",
                s.single_lane,
                can,
                this,
                move |t, v| {
                    if let Some(s) = seg_mut(t, i) {
                        s.single_lane = v;
                    }
                },
            ));
        if can {
            r = r.child(remove::<S>(format!("trn-s-x-{i}"), this, move |t| {
                if i < t.segments.len() {
                    t.segments.remove(i);
                }
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
}
