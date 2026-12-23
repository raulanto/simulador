//! Configuración en secciones plegables: red, vehículos, bandas y movimientos.

use brew_core::transport::{
    Battery, Conveyor, MoveKind, MoveRule, Transport, Vehicle, VehicleKind,
};
use brew_core::{ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::{Accordion, AccordionItem},
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::network::{fresh, nodes_of};
use crate::app::PlantWindow;
use crate::views::doc_fields::{num, pick, remove, row, switch, text};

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
    Accordion::new("trn-config")
        .multiple()
        .item(
            AccordionItem::new(format!("Nodos{}", n(t.nodes.len())))
                .child(super::network::nodes(plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Segmentos{}", n(t.segments.len())))
                .child(super::network::segments(plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Vehículos{}", n(t.vehicles.len())))
                .child(vehicles(plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Bandas{}", n(t.conveyors.len())))
                .child(conveyors(plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Movimientos{}", n(t.moves.len())))
                .child(moves(plant, can, this, cx)),
        )
        .into_any_element()
}

fn veh(t: &mut S, i: usize) -> Option<&mut Vehicle> {
    t.vehicles.get_mut(i)
}

fn kinds() -> Vec<(String, String)> {
    VehicleKind::ALL
        .iter()
        .map(|k| (format!("{k:?}"), k.label().to_string()))
        .collect()
}

fn kind_of(v: &str) -> Option<VehicleKind> {
    VehicleKind::ALL.into_iter().find(|k| format!("{k:?}") == v)
}

/// Un campo numérico de un vehículo.
macro_rules! vnum {
    ($id:expr, $label:expr, $unit:expr, $help:expr, $v:expr, $this:expr, $i:expr, |$x:ident, $val:ident| $set:expr) => {
        num::<S>($id, $label, $unit, $help, $v, $this, move |t, $val| {
            if let Some($x) = veh(t, $i) {
                $set;
            }
        })
    };
}

fn vehicles(plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let p = &plant.project;
    let t = &p.transport;
    let new = add(
        "trn-agregar-veh",
        "Agregar vehículo",
        can && !t.nodes.is_empty(),
        this,
        |t| {
            let Some(home) = t.nodes.first().map(|n| n.id.clone()) else {
                return;
            };
            let id = fresh("mc", |k| t.vehicle(&ElementId::new(k)).is_some());
            t.vehicles.push(Vehicle {
                name: id.0.to_uppercase(),
                id,
                kind: VehicleKind::Forklift,
                home,
                speed_loaded: 1.5,
                speed_empty: 2.0,
                capacity: 1.0,
                load_s: 30.0,
                unload_s: 30.0,
                battery: None,
                equipment_id: None,
                cost_per_h: 0.0,
                cost_per_km: 0.0,
            });
        },
    );
    let mut equipment = vec![(String::new(), "Ninguno".to_string())];
    equipment.extend(p.equipment.iter().map(|e| (e.id.0.clone(), e.tag.clone())));
    let mut out = div().flex().flex_col();
    for (i, v) in t.vehicles.iter().enumerate() {
        let mut r = row(cx)
            .child(text::<S>(
                format!("trn-v-name-{i}"),
                "Nombre",
                &v.name,
                this,
                move |t, s| {
                    if let Some(v) = veh(t, i) {
                        v.name = s;
                    }
                },
            ))
            .child(pick::<S>(
                format!("trn-v-k-{i}"),
                "Tipo",
                kinds(),
                &format!("{:?}", v.kind),
                can,
                this,
                move |t, s| {
                    if let (Some(v), Some(k)) = (veh(t, i), kind_of(&s)) {
                        v.kind = k;
                    }
                },
            ))
            .child(pick::<S>(
                format!("trn-v-h-{i}"),
                "Sale de",
                nodes_of(t),
                &v.home.0,
                can,
                this,
                move |t, s| {
                    if let Some(v) = veh(t, i) {
                        v.home = ElementId::new(s);
                    }
                },
            ))
            .child(vnum!(
                format!("trn-v-sl-{i}"),
                "Cargado",
                "m/s",
                "Velocidad con carga.",
                v.speed_loaded,
                this,
                i,
                |v, x| v.speed_loaded = x
            ))
            .child(vnum!(
                format!("trn-v-se-{i}"),
                "Vacío",
                "m/s",
                "Velocidad sin carga.",
                v.speed_empty,
                this,
                i,
                |v, x| v.speed_empty = x
            ))
            .child(vnum!(
                format!("trn-v-cap-{i}"),
                "Capacidad",
                "tarimas",
                "Hoy cada viaje lleva una carga.",
                v.capacity,
                this,
                i,
                |v, x| v.capacity = x
            ))
            .child(vnum!(
                format!("trn-v-ld-{i}"),
                "Cargar",
                "s",
                "",
                v.load_s,
                this,
                i,
                |v, x| v.load_s = x
            ))
            .child(vnum!(
                format!("trn-v-ul-{i}"),
                "Descargar",
                "s",
                "",
                v.unload_s,
                this,
                i,
                |v, x| v.unload_s = x
            ))
            .child(vnum!(
                format!("trn-v-ch-{i}"),
                "Costo",
                "$/h",
                "Por hora en servicio.",
                v.cost_per_h,
                this,
                i,
                |v, x| v.cost_per_h = x
            ))
            .child(vnum!(
                format!("trn-v-ck-{i}"),
                "Costo",
                "$/km",
                "Por km recorrido.",
                v.cost_per_km,
                this,
                i,
                |v, x| v.cost_per_km = x
            ))
            .child(pick::<S>(
                format!("trn-v-eq-{i}"),
                "Equipo (fallas y turnos)",
                equipment.clone(),
                v.equipment_id.as_ref().map_or("", |e| e.0.as_str()),
                can,
                this,
                move |t, s| {
                    if let Some(v) = veh(t, i) {
                        v.equipment_id = (!s.is_empty()).then(|| ElementId::new(s));
                    }
                },
            ))
            .child(switch::<S>(
                format!("trn-v-b-{i}"),
                "Batería",
                v.battery.is_some(),
                can,
                this,
                move |t, on| {
                    if let Some(v) = veh(t, i) {
                        v.battery = on.then(|| Battery {
                            autonomy_min: 240.0,
                            charge_min: 60.0,
                            low_pct: 20.0,
                            charger: v.home.clone(),
                        });
                    }
                },
            ));
        if let Some(b) = &v.battery {
            r = r
                .child(vnum!(
                    format!("trn-v-ba-{i}"),
                    "Autonomía",
                    "min",
                    "Andando; parado no gasta.",
                    b.autonomy_min,
                    this,
                    i,
                    |v, x| if let Some(b) = &mut v.battery {
                        b.autonomy_min = x
                    }
                ))
                .child(vnum!(
                    format!("trn-v-bc-{i}"),
                    "Carga completa",
                    "min",
                    "",
                    b.charge_min,
                    this,
                    i,
                    |v, x| if let Some(b) = &mut v.battery {
                        b.charge_min = x
                    }
                ))
                .child(vnum!(
                    format!("trn-v-bl-{i}"),
                    "Ir a cargar bajo",
                    "%",
                    "Al terminar un viaje con menos, va al cargador.",
                    b.low_pct,
                    this,
                    i,
                    |v, x| if let Some(b) = &mut v.battery {
                        b.low_pct = x
                    }
                ))
                .child(pick::<S>(
                    format!("trn-v-bn-{i}"),
                    "Cargador",
                    nodes_of(t),
                    &b.charger.0,
                    can,
                    this,
                    move |t, s| {
                        if let Some(b) = veh(t, i).and_then(|v| v.battery.as_mut()) {
                            b.charger = ElementId::new(s);
                        }
                    },
                ));
        }
        if can {
            r = r.child(remove::<S>(format!("trn-v-x-{i}"), this, move |t| {
                if i < t.vehicles.len() {
                    t.vehicles.remove(i);
                }
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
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
