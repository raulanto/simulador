//! Políticas de reposición por material: regla, demanda esperada, stock de seguridad y vida
//! de anaquel, con el stock de seguridad y el punto de reorden que dan.

use brew_core::supply::{Policy, Rule, Safety};
use brew_core::{ElementId, Plant};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::settings::{S, add, materials, suppliers};
use crate::app::PlantWindow;
use crate::views::doc_fields::{num, pick, remove, row};
use crate::views::format;

fn pol(s: &mut S, i: usize) -> Option<&mut Policy> {
    s.policies.get_mut(i)
}

pub(super) fn policies(
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let s = &plant.project.supply;
    let inv = &plant.project.inventory;
    let free = inv
        .materials
        .iter()
        .find(|m| s.policy(&m.id).is_none())
        .map(|m| (m.id.clone(), m.supplier_id.clone()));
    let first_supplier = inv.suppliers.first().map(|x| x.id.clone());
    let new = add(
        "inv-agregar-pol",
        "Agregar política",
        can && free.is_some(),
        this,
        move |s| {
            let Some((m, sup)) = free.clone() else { return };
            let Some(sup) = sup.or(first_supplier.clone()) else {
                return;
            };
            s.policies.push(Policy {
                material_id: m,
                supplier_id: sup,
                rule: Rule::FixedQty { q: 100.0 },
                demand_per_day: 10.0,
                demand_sd_per_day: 0.0,
                safety: Safety::Service(0.95),
                shelf_days: None,
            })
        },
    );
    let rules = vec![
        ("sq".to_string(), "(s, Q) cantidad fija".to_string()),
        ("ss".to_string(), "(s, S) mínimo y máximo".to_string()),
        ("rs".to_string(), "(R, S) revisión periódica".to_string()),
    ];
    let safeties = vec![
        ("servicio".to_string(), "Por nivel de servicio".to_string()),
        ("fijo".to_string(), "Fijo".to_string()),
    ];
    let mut out = div().flex().flex_col();
    for (i, p) in s.policies.iter().enumerate() {
        let u = inv.material(&p.material_id).map_or("", |m| m.unit.symbol());
        let mut r = row(cx)
            .child(pick::<S>(
                format!("inv-p-m-{i}"),
                "Material",
                materials(plant),
                &p.material_id.0,
                can,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.material_id = ElementId::new(v);
                    }
                },
            ))
            .child(pick::<S>(
                format!("inv-p-s-{i}"),
                "Proveedor",
                suppliers(plant),
                &p.supplier_id.0,
                can,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.supplier_id = ElementId::new(v);
                    }
                },
            ))
            .child(pick::<S>(
                format!("inv-p-r-{i}"),
                "Regla",
                rules.clone(),
                match p.rule {
                    Rule::FixedQty { .. } => "sq",
                    Rule::UpTo { .. } => "ss",
                    Rule::Periodic { .. } => "rs",
                },
                can,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        let size = match p.rule {
                            Rule::FixedQty { q } => q,
                            Rule::UpTo { max } | Rule::Periodic { max, .. } => max,
                        };
                        p.rule = match v.as_str() {
                            "ss" => Rule::UpTo { max: size },
                            "rs" => Rule::Periodic {
                                every_days: 7.0,
                                max: size,
                            },
                            _ => Rule::FixedQty { q: size },
                        };
                    }
                },
            ));
        r = match p.rule {
            Rule::FixedQty { q } => r.child(num::<S>(
                format!("inv-p-q-{i}"),
                "Q",
                u,
                "Lo que se pide cada vez.",
                q,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.rule = Rule::FixedQty { q: v };
                    }
                },
            )),
            Rule::UpTo { max } => r.child(num::<S>(
                format!("inv-p-max-{i}"),
                "Máximo (S)",
                u,
                "Se pide lo que falta para llegar aquí.",
                max,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.rule = Rule::UpTo { max: v };
                    }
                },
            )),
            Rule::Periodic { every_days, max } => r
                .child(num::<S>(
                    format!("inv-p-cada-{i}"),
                    "Revisar cada",
                    "d",
                    "",
                    every_days,
                    this,
                    move |s, v| {
                        if let Some(p) = pol(s, i) {
                            p.rule = Rule::Periodic { every_days: v, max };
                        }
                    },
                ))
                .child(num::<S>(
                    format!("inv-p-hasta-{i}"),
                    "Hasta (S)",
                    u,
                    "",
                    max,
                    this,
                    move |s, v| {
                        if let Some(p) = pol(s, i) {
                            p.rule = Rule::Periodic { every_days, max: v };
                        }
                    },
                )),
        };
        r = r
            .child(num::<S>(
                format!("inv-p-d-{i}"),
                "Demanda",
                &format!("{u}/d"),
                "Media que se espera por día.",
                p.demand_per_day,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.demand_per_day = v;
                    }
                },
            ))
            .child(num::<S>(
                format!("inv-p-sd-{i}"),
                "Desviación",
                &format!("{u}/d"),
                "De la demanda diaria.",
                p.demand_sd_per_day,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.demand_sd_per_day = v;
                    }
                },
            ))
            .child(pick::<S>(
                format!("inv-p-ss-{i}"),
                "Stock de seguridad",
                safeties.clone(),
                match p.safety {
                    Safety::Service(_) => "servicio",
                    Safety::Fixed(_) => "fijo",
                },
                can,
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.safety = if v == "fijo" {
                            Safety::Fixed(0.0)
                        } else {
                            Safety::Service(0.95)
                        };
                    }
                },
            ))
            .child(match p.safety {
                Safety::Service(l) => num::<S>(
                    format!("inv-p-nivel-{i}"),
                    "Nivel de servicio",
                    "%",
                    "Probabilidad de no quedarse sin material en un ciclo.",
                    100.0 * l,
                    this,
                    move |s, v| {
                        if let Some(p) = pol(s, i) {
                            p.safety = Safety::Service(v / 100.0);
                        }
                    },
                ),
                Safety::Fixed(v) => num::<S>(
                    format!("inv-p-fijo-{i}"),
                    "Cantidad",
                    u,
                    "",
                    v,
                    this,
                    move |s, x| {
                        if let Some(p) = pol(s, i) {
                            p.safety = Safety::Fixed(x);
                        }
                    },
                ),
            })
            .child(num::<S>(
                format!("inv-p-vida-{i}"),
                "Vida de anaquel",
                "d",
                "0: lo que llega no caduca.",
                p.shelf_days.unwrap_or(0.0),
                this,
                move |s, v| {
                    if let Some(p) = pol(s, i) {
                        p.shelf_days = (v > 0.0).then_some(v);
                    }
                },
            ))
            .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                "SS {} · s {}",
                format::value(s.safety_stock(p), u),
                format::value(s.reorder_point(p), u)
            )));
        if can {
            r = r.child(remove::<S>(format!("inv-p-x-{i}"), this, move |s| {
                if i < s.policies.len() {
                    s.policies.remove(i);
                }
            }));
        }
        out = out.child(r);
    }
    out.child(new).into_any_element()
}
