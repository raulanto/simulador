//! Máquinas de la línea en orden, con su velocidad, rechazo, transportador y cambio de formato.

use brew_core::packaging::{Packaging, Role, Station};
use brew_core::{ElementId, EquipmentKind, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::doc_fields::{num, pick, remove, row};

type K = Packaging;

pub(super) fn stations(
    k: &K,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let machines: Vec<(String, String)> = p
        .equipment
        .iter()
        .filter(|e| e.kind == EquipmentKind::Generic)
        .map(|e| (e.id.0.clone(), e.tag.clone()))
        .collect();
    let roles: Vec<(String, String)> = Role::ALL
        .iter()
        .map(|r| (r.key().to_string(), r.label().to_string()))
        .collect();
    let add = {
        let this = this.clone();
        let free = p
            .equipment
            .iter()
            .find(|e| e.kind == EquipmentKind::Generic && k.station(&e.id).is_none())
            .map(|e| e.id.clone());
        Button::new("env-agregar", "Agregar máquina")
            .icon(IconName::Plus)
            .variant(ButtonVariant::Ghost)
            .disabled(!can || free.is_none())
            .on_click(move |_, _, cx| {
                let Some(id) = free.clone() else { return };
                this.update(cx, |w, cx| {
                    w.doc_edit::<K>(|k| {
                        k.stations.push(Station {
                            equipment_id: id,
                            role: Role::Labeler,
                            rate_per_min: 60.0,
                            heads: 0,
                            reject_pct: 0.0,
                            buffer: 24,
                            setup_min: 0.0,
                        })
                    });
                    cx.notify();
                })
            })
    };
    div()
        .flex()
        .flex_col()
        .children(k.stations.iter().enumerate().map(|(i, s)| {
            let unit = match s.role {
                Role::CasePacker => "cajas/min",
                Role::Palletizer => "tarimas/min",
                _ => "bpm",
            };
            row(cx)
                .child(pick::<K>(
                    format!("env-s-eq-{i}"),
                    "Máquina",
                    machines.clone(),
                    &s.equipment_id.0,
                    can,
                    this,
                    move |k, v| {
                        if let Some(s) = k.stations.get_mut(i) {
                            s.equipment_id = ElementId::new(v);
                        }
                    },
                ))
                .child(pick::<K>(
                    format!("env-s-rol-{i}"),
                    "Hace",
                    roles.clone(),
                    s.role.key(),
                    can,
                    this,
                    move |k, v| {
                        if let (Some(s), Some(r)) = (
                            k.stations.get_mut(i),
                            Role::ALL.iter().find(|r| r.key() == v),
                        ) {
                            s.role = *r;
                        }
                    },
                ))
                .child(num::<K>(
                    format!("env-s-vel-{i}"),
                    "Velocidad",
                    unit,
                    "Unidades que salen por minuto; da el ciclo ideal del OEE",
                    s.rate_per_min,
                    this,
                    move |k, v| {
                        if let Some(s) = k.stations.get_mut(i) {
                            s.rate_per_min = v;
                        }
                    },
                ))
                .child(num::<K>(
                    format!("env-s-cab-{i}"),
                    "Cabezales",
                    "",
                    "",
                    f64::from(s.heads),
                    this,
                    move |k, v| {
                        if let Some(s) = k.stations.get_mut(i) {
                            s.heads = v.max(0.0) as u32;
                        }
                    },
                ))
                .child(num::<K>(
                    format!("env-s-rech-{i}"),
                    "Rechazo",
                    "%",
                    "Al azar, con la semilla del proyecto",
                    s.reject_pct,
                    this,
                    move |k, v| {
                        if let Some(s) = k.stations.get_mut(i) {
                            s.reject_pct = v;
                        }
                    },
                ))
                .child(num::<K>(
                    format!("env-s-banda-{i}"),
                    "Transportador",
                    "unidades",
                    "Lo que acumula entre esta máquina y la siguiente",
                    f64::from(s.buffer),
                    this,
                    move |k, v| {
                        if let Some(s) = k.stations.get_mut(i) {
                            s.buffer = v.max(0.0) as u32;
                        }
                    },
                ))
                .child(num::<K>(
                    format!("env-s-cambio-{i}"),
                    "Cambio de formato",
                    "min",
                    "Al empezar a envasar",
                    s.setup_min,
                    this,
                    move |k, v| {
                        if let Some(s) = k.stations.get_mut(i) {
                            s.setup_min = v;
                        }
                    },
                ))
                .child(remove::<K>(format!("env-s-quitar-{i}"), this, move |k| {
                    if i < k.stations.len() {
                        k.stations.remove(i);
                    }
                }))
        }))
        .child(add)
        .into_any_element()
}
