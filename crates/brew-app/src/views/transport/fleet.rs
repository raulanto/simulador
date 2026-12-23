//! Vehículos de la red: montacargas y AGV, con capacidad, batería y equipo.

use brew_core::transport::{Battery, Transport, Vehicle, VehicleKind};
use brew_core::{ElementId, Plant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::network::{fresh, nodes_of};
use crate::app::PlantWindow;
use crate::views::doc_fields::{num, pick, remove, row, switch, text};

pub(super) type S = Transport;
use super::settings::add;

fn veh(t: &mut S, i: usize) -> Option<&mut Vehicle> {
    t.vehicles.get_mut(i)
}

pub(super) fn kinds() -> Vec<(String, String)> {
    VehicleKind::ALL
        .iter()
        .map(|k| (format!("{k:?}"), k.label().to_string()))
        .collect()
}

pub(super) fn kind_of(v: &str) -> Option<VehicleKind> {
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

pub(super) fn vehicles(
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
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
