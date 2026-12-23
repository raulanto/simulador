//! Configuración en secciones plegables: red, vehículos, bandas y movimientos.

use brew_core::transport::{Conveyor, MoveKind, MoveRule, Transport};
use brew_core::{ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::Accordion,
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fleet::{kind_of, kinds};
use super::network::{fresh, nodes_of};
use crate::app::PlantWindow;
use crate::app::config_mode::TransportPart;
use crate::views::doc_fields::{num, pick, remove, row, text};

pub(super) type S = Transport;

pub(super) fn add(
    id: &'static str,
    label: &'static str,
    can: bool,
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut S) + 'static,
) -> AnyElement {
    let this = this.clone();
    Button::new(id, label)
        .icon(IconName::Plus)
        .variant(ButtonVariant::Ghost)
        .disabled(!can)
        .on_click(move |_, _, cx| {
            this.update(cx, |w, cx| {
                w.doc_edit::<S>(|s| f(s));
                cx.notify();
            })
        })
        .into_any_element()
}

pub(super) fn settings(
    plant: &Plant,
    can: bool,
    advanced: bool,
    first: Option<TransportPart>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let t = &plant.project.transport;
    let n = |k: usize| {
        if k > 0 {
            format!(" ({k})")
        } else {
            String::new()
        }
    };
    // El id cambia con lo que se ve: el acordeón recuerda qué está abierto por posición.
    let mut acc = Accordion::new(format!("trn-config-{advanced}-{first:?}")).multiple();
    if first.is_some() {
        acc = acc.first_open();
    }
    for part in crate::app::config_mode::shown(advanced, first) {
        let (title, body): (String, AnyElement) = match part {
            TransportPart::Nodes => (
                format!("Nodos{}", n(t.nodes.len())),
                super::network::nodes(plant, can, this, cx),
            ),
            TransportPart::Segments => (
                format!("Segmentos{}", n(t.segments.len())),
                super::network::segments(plant, can, this, cx),
            ),
            TransportPart::Vehicles => (
                format!("Vehículos{}", n(t.vehicles.len())),
                super::fleet::vehicles(plant, can, this, cx),
            ),
            TransportPart::Conveyors => (
                format!("Bandas{}", n(t.conveyors.len())),
                conveyors(plant, can, this, cx),
            ),
            TransportPart::Moves => (
                format!("Movimientos{}", n(t.moves.len())),
                moves(plant, can, this, cx),
            ),
        };
        acc = acc.item(crate::views::result_tabs::item(part, title, body, cx));
    }
    acc.into_any_element()
}

/// Nombre corto de cada sección, para el aviso de ajustes avanzados activos.
pub(super) fn label(p: TransportPart) -> &'static str {
    match p {
        TransportPart::Nodes => "Nodos",
        TransportPart::Segments => "Segmentos",
        TransportPart::Vehicles => "Vehículos",
        TransportPart::Conveyors => "Bandas",
        TransportPart::Moves => "Movimientos",
    }
}

fn belt(t: &mut S, i: usize) -> Option<&mut Conveyor> {
    t.conveyors.get_mut(i)
}

fn conveyors(plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let t = &plant.project.transport;
    let new = add(
        "trn-agregar-banda",
        "Agregar banda",
        can && t.nodes.len() >= 2,
        this,
        |t| {
            let (Some(a), Some(b)) = (t.nodes.first(), t.nodes.get(1)) else {
                return;
            };
            let (from, to) = (a.id.clone(), b.id.clone());
            let id = fresh("cv", |k| t.conveyor(&ElementId::new(k)).is_some());
            t.conveyors.push(Conveyor {
                name: id.0.to_uppercase(),
                id,
                from,
                to,
                length_m: 10.0,
                speed: 0.5,
                cell_m: 1.2,
                accumulating: true,
                equipment_id: None,
            });
        },
    );
    let mut out = div().flex().flex_col();
    for (i, c) in t.conveyors.iter().enumerate() {
        let mut r = row(cx)
            .child(text::<S>(format!("trn-c-name-{i}"), "Nombre", &c.name, this, move |t, s| {
                if let Some(c) = belt(t, i) {
                    c.name = s;
                }
            }))
            .child(pick::<S>(format!("trn-c-a-{i}"), "De", nodes_of(t), &c.from.0, can, this, move |t, s| {
                if let Some(c) = belt(t, i) {
                    c.from = ElementId::new(s);
                }
            }))
            .child(pick::<S>(format!("trn-c-b-{i}"), "A", nodes_of(t), &c.to.0, can, this, move |t, s| {
                if let Some(c) = belt(t, i) {
                    c.to = ElementId::new(s);
                }
            }))
            .child(num::<S>(format!("trn-c-l-{i}"), "Largo", "m", "", c.length_m, this, move |t, x| {
                if let Some(c) = belt(t, i) {
                    c.length_m = x;
                }
            }))
            .child(num::<S>(format!("trn-c-v-{i}"), "Velocidad", "m/s", "", c.speed, this, move |t, x| {
                if let Some(c) = belt(t, i) {
                    c.speed = x;
                }
            }))
            .child(num::<S>(
                format!("trn-c-c-{i}"),
                "Celda",
                "m",
                "Lo que ocupa una carga: caben largo ÷ celda, y entra otra cuando la anterior avanzó una celda.",
                c.cell_m,
                this,
                move |t, x| {
                    if let Some(c) = belt(t, i) {
                        c.cell_m = x;
                    }
                },
            ));
        if can {
            r = r.child(remove::<S>(format!("trn-c-x-{i}"), this, move |t| {
                if i < t.conveyors.len() {
                    let id = t.conveyors.remove(i).id;
                    t.moves.retain(|m| m.conveyor.as_ref() != Some(&id));
                }
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
}

fn rule(t: &mut S, i: usize) -> Option<&mut MoveRule> {
    t.moves.get_mut(i)
}

fn moves(plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let p = &plant.project;
    let t = &p.transport;
    let free = MoveKind::ALL.into_iter().find(|k| t.rule(*k).is_none());
    let new = add(
        "trn-agregar-mov",
        "Agregar movimiento",
        can && free.is_some() && t.nodes.len() >= 2,
        this,
        move |t| {
            let (Some(kind), Some(a), Some(b)) = (free, t.nodes.first(), t.nodes.get(1)) else {
                return;
            };
            let (from, to) = (a.id.clone(), b.id.clone());
            t.moves.push(MoveRule {
                kind,
                from,
                to,
                conveyor: None,
                vehicle_kind: None,
                location: String::new(),
            });
        },
    );
    let mut belts = vec![(String::new(), "Vehículo".to_string())];
    belts.extend(t.conveyors.iter().map(|c| (c.id.0.clone(), c.name.clone())));
    let mut which = vec![(String::new(), "Cualquiera".to_string())];
    which.extend(kinds());
    let places: Vec<(String, String)> = std::iter::once((String::new(), "Donde quedó".to_string()))
        .chain(p.inventory.warehouses.iter().flat_map(|w| {
            w.locations.iter().map(move |l| {
                let name = if l.name.is_empty() { &l.code } else { &l.name };
                (l.code.clone(), format!("{} · {name}", w.name))
            })
        }))
        .collect();
    let mut out = div().flex().flex_col();
    for (i, m) in t.moves.iter().enumerate() {
        let mut r = row(cx)
            .child(div().text_sm().child(m.kind.label()))
            .child(pick::<S>(
                format!("trn-m-a-{i}"),
                "De",
                nodes_of(t),
                &m.from.0,
                can,
                this,
                move |t, s| {
                    if let Some(m) = rule(t, i) {
                        m.from = ElementId::new(s);
                    }
                },
            ))
            .child(pick::<S>(
                format!("trn-m-b-{i}"),
                "A",
                nodes_of(t),
                &m.to.0,
                can,
                this,
                move |t, s| {
                    if let Some(m) = rule(t, i) {
                        m.to = ElementId::new(s);
                    }
                },
            ))
            .child(pick::<S>(
                format!("trn-m-c-{i}"),
                "Por",
                belts.clone(),
                m.conveyor.as_ref().map_or("", |c| c.0.as_str()),
                can,
                this,
                move |t, s| {
                    if let Some(m) = rule(t, i) {
                        m.conveyor = (!s.is_empty()).then(|| ElementId::new(s));
                    }
                },
            ))
            .child(pick::<S>(
                format!("trn-m-k-{i}"),
                "Vehículo",
                which.clone(),
                &m.vehicle_kind.map_or(String::new(), |k| format!("{k:?}")),
                can,
                this,
                move |t, s| {
                    if let Some(m) = rule(t, i) {
                        m.vehicle_kind = kind_of(&s);
                    }
                },
            ));
        if m.kind == MoveKind::FinishedGoods {
            r = r.child(pick::<S>(
                format!("trn-m-l-{i}"),
                "Ubicación al llegar",
                places.clone(),
                &m.location,
                can,
                this,
                move |t, s| {
                    if let Some(m) = rule(t, i) {
                        m.location = s;
                    }
                },
            ));
        }
        if can {
            r = r.child(remove::<S>(format!("trn-m-x-{i}"), this, move |t| {
                if i < t.moves.len() {
                    t.moves.remove(i);
                }
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
}
