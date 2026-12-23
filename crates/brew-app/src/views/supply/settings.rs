//! Configuración en secciones plegables: costo de mantener, políticas por material, términos
//! de cada proveedor y pedidos de clientes.

use brew_core::supply::{CustomerDemand, Supply, Terms};
use brew_core::{Distribution, ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::Accordion,
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::dist::dist;
use crate::app::PlantWindow;
use crate::app::config_mode::SupplyPart;
use crate::views::doc_fields::{num, pick, remove, row, switch};

pub(super) type S = Supply;

fn ter(s: &mut S, i: usize) -> Option<&mut Terms> {
    s.terms.get_mut(i)
}

fn dem(s: &mut S, i: usize) -> Option<&mut CustomerDemand> {
    s.demand.get_mut(i)
}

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
    first: Option<SupplyPart>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let s = &plant.project.supply;
    let n = |k: usize| {
        if k > 0 {
            format!(" ({k})")
        } else {
            String::new()
        }
    };
    // El id cambia con lo que se ve: el acordeón recuerda qué está abierto por posición.
    let mut acc = Accordion::new(format!("inv-config-{advanced}-{first:?}")).multiple();
    if first.is_some() {
        acc = acc.first_open();
    }
    for part in crate::app::config_mode::shown(advanced, first) {
        let (title, body): (String, AnyElement) = match part {
            SupplyPart::General => (
                "General".into(),
                row(cx)
                    .child(num::<S>(
                        "inv-mantener".into(),
                        "Costo de mantener",
                        "% al año",
                        "Sobre el valor del inventario promedio.",
                        s.holding_pct_year,
                        this,
                        |s, v| s.holding_pct_year = v,
                    ))
                    .into_any_element(),
            ),
            SupplyPart::Policies => (
                format!("Políticas de reposición{}", n(s.policies.len())),
                super::policies::policies(plant, can, this, cx),
            ),
            SupplyPart::Terms => (
                format!("Proveedores{}", n(s.terms.len())),
                terms(plant, can, this, cx),
            ),
            SupplyPart::Demand => (
                format!("Demanda de clientes{}", n(s.demand.len())),
                demand(plant, can, this, cx),
            ),
        };
        acc = acc.item(crate::views::result_tabs::item(part, title, body, cx));
    }
    acc.into_any_element()
}

/// Nombre corto de cada sección, para el aviso de ajustes avanzados activos.
pub(super) fn label(p: SupplyPart) -> &'static str {
    match p {
        SupplyPart::General => "Costo de mantener",
        SupplyPart::Policies => "Políticas de reposición",
        SupplyPart::Terms => "Proveedores",
        SupplyPart::Demand => "Demanda de clientes",
    }
}

pub(super) fn materials(plant: &Plant) -> Vec<(String, String)> {
    let inv = &plant.project.inventory;
    inv.materials
        .iter()
        .map(|m| (m.id.0.clone(), m.name.clone()))
        .collect()
}

pub(super) fn suppliers(plant: &Plant) -> Vec<(String, String)> {
    let inv = &plant.project.inventory;
    inv.suppliers
        .iter()
        .map(|m| (m.id.0.clone(), m.name.clone()))
        .collect()
}

fn terms(plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let s = &plant.project.supply;
    let free = plant
        .project
        .inventory
        .suppliers
        .iter()
        .find(|x| s.terms(&x.id).is_none())
        .map(|x| x.id.clone());
    let new = add(
        "inv-agregar-prov",
        "Agregar proveedor",
        can && free.is_some(),
        this,
        move |s| {
            let Some(id) = free.clone() else { return };
            s.terms.push(Terms {
                supplier_id: id,
                lead_days: Distribution::Fixed(3.0),
                min_order: 0.0,
                multiple: 0.0,
                order_cost: 0.0,
            })
        },
    );
    let mut out = div().flex().flex_col();
    for (i, t) in s.terms.iter().enumerate() {
        let mut r = row(cx).child(pick::<S>(
            format!("inv-t-s-{i}"),
            "Proveedor",
            suppliers(plant),
            &t.supplier_id.0,
            can,
            this,
            move |s, v| {
                if let Some(t) = ter(s, i) {
                    t.supplier_id = ElementId::new(v);
                }
            },
        ));
        r = r.children(dist(
            &format!("inv-t-l-{i}"),
            "Tiempo de entrega",
            "d",
            t.lead_days,
            can,
            this,
            move |s, d| {
                if let Some(t) = ter(s, i) {
                    t.lead_days = d;
                }
            },
        ));
        r = r
            .child(num::<S>(
                format!("inv-t-min-{i}"),
                "Pedido mínimo",
                "",
                "",
                t.min_order,
                this,
                move |s, v| {
                    if let Some(t) = ter(s, i) {
                        t.min_order = v;
                    }
                },
            ))
            .child(num::<S>(
                format!("inv-t-mul-{i}"),
                "Múltiplo",
                "",
                "0 o 1: cualquier cantidad.",
                t.multiple,
                this,
                move |s, v| {
                    if let Some(t) = ter(s, i) {
                        t.multiple = v;
                    }
                },
            ))
            .child(num::<S>(
                format!("inv-t-c-{i}"),
                "Costo por pedido",
                "$",
                "",
                t.order_cost,
                this,
                move |s, v| {
                    if let Some(t) = ter(s, i) {
                        t.order_cost = v;
                    }
                },
            ));
        if can {
            r = r.child(remove::<S>(format!("inv-t-x-{i}"), this, move |s| {
                if i < s.terms.len() {
                    s.terms.remove(i);
                }
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
}

fn demand(plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let s = &plant.project.supply;
    let first = plant
        .project
        .inventory
        .materials
        .iter()
        .find(|m| m.kind == brew_core::materials::MaterialKind::Packaged)
        .or(plant.project.inventory.materials.first())
        .map(|m| m.id.clone());
    let new = add(
        "inv-agregar-dem",
        "Agregar demanda",
        can && first.is_some(),
        this,
        move |s| {
            let Some(id) = first.clone() else { return };
            s.demand.push(CustomerDemand {
                material_id: id,
                every_h: Distribution::Exponential { mean: 8.0 },
                quantity: Distribution::Fixed(12.0),
                backorder: true,
            })
        },
    );
    let mut out = div().flex().flex_col();
    for (i, d) in s.demand.iter().enumerate() {
        let mut r = row(cx).child(pick::<S>(
            format!("inv-d-m-{i}"),
            "Material",
            materials(plant),
            &d.material_id.0,
            can,
            this,
            move |s, v| {
                if let Some(d) = dem(s, i) {
                    d.material_id = ElementId::new(v);
                }
            },
        ));
        r = r.children(dist(
            &format!("inv-d-e-{i}"),
            "Entre pedidos",
            "h",
            d.every_h,
            can,
            this,
            move |s, x| {
                if let Some(d) = dem(s, i) {
                    d.every_h = x;
                }
            },
        ));
        r = r.children(dist(
            &format!("inv-d-q-{i}"),
            "Cantidad",
            "",
            d.quantity,
            can,
            this,
            move |s, x| {
                if let Some(d) = dem(s, i) {
                    d.quantity = x;
                }
            },
        ));
        r = r.child(switch::<S>(
            format!("inv-d-b-{i}"),
            "Lo que falta queda pendiente",
            d.backorder,
            can,
            this,
            move |s, v| {
                if let Some(d) = dem(s, i) {
                    d.backorder = v;
                }
            },
        ));
        if can {
            r = r.child(remove::<S>(format!("inv-d-x-{i}"), this, move |s| {
                if i < s.demand.len() {
                    s.demand.remove(i);
                }
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
}
