//! Costo estándar de materiales, agua y servicios, e indirectos.

use brew_core::Plant;
use brew_core::cost::{CostSettings, Every, Overhead, Service, StandardCost};
use ely_gpui_component::forms::{Choice, Select};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{rate, remove, row, text};
use super::settings::add;
use crate::app::PlantWindow;
use crate::views::form;

pub(super) fn materials(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let inv = &plant.project.inventory;
    let choices: Vec<Choice> = inv
        .materials
        .iter()
        .filter(|m| !c.materials.iter().any(|s| s.material_id == m.id))
        .map(|m| Choice::new(m.id.0.clone(), m.name.clone()))
        .collect();
    let pick = {
        let this = this.clone();
        form::select(
            "cos-mat-nuevo",
            choices,
            Some("+ Costo estándar de un material…"),
            "Todos tienen costo estándar",
        )
        .disabled(!can)
        .on_change(move |v, _, cx| {
            let id = brew_core::ElementId::new(v.to_string());
            this.update(cx, |w, cx| {
                w.cost_edit(|c| {
                    c.materials.push(StandardCost {
                        material_id: id,
                        ..StandardCost::default()
                    })
                });
                cx.notify();
            })
        })
    };
    div()
        .flex()
        .flex_col()
        .children(c.materials.iter().enumerate().map(|(i, m)| {
            let (name, unit) = inv
                .material(&m.material_id)
                .map_or((m.material_id.0.clone(), ""), |x| {
                    (x.name.clone(), x.unit.symbol())
                });
            row(cx)
                .child(div().min_w(gpui::px(180.0)).text_sm().child(name))
                .child(rate(
                    format!("cos-mat-{i}"),
                    "Costo estándar",
                    &format!("/{unit}"),
                    "Se usa cuando el lote no trae precio de la factura.",
                    &m.per_unit,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.materials.get_mut(i) {
                            x.per_unit = r
                        }
                    },
                ))
                .child(remove(format!("cos-mat-quitar-{i}"), this, move |c| {
                    if i < c.materials.len() {
                        c.materials.remove(i);
                    }
                }))
        }))
        .child(div().pt_2().max_w(gpui::px(360.0)).child(pick))
        .into_any_element()
}

pub(super) fn services(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .children(c.services.iter().enumerate().map(|(i, s)| {
            row(cx)
                .child(text(
                    format!("cos-srv-{i}"),
                    "Servicio",
                    &s.name,
                    this,
                    move |c, t| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.name = t
                        }
                    },
                ))
                .child(text(
                    format!("cos-srv-u-{i}"),
                    "Unidad",
                    &s.unit,
                    this,
                    move |c, t| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.unit = t
                        }
                    },
                ))
                .child(rate(
                    format!("cos-srv-p-{i}"),
                    "Precio",
                    &format!("/{}", s.unit),
                    "Por unidad del servicio.",
                    &s.price,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.price = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-srv-l-{i}"),
                    "Por lote",
                    &s.unit,
                    "Cantidad que usa cada lote.",
                    &s.per_batch,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.per_batch = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-srv-h-{i}"),
                    "Por hora",
                    &s.unit,
                    "Cantidad por hora de operación.",
                    &s.per_hour,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.per_hour = r
                        }
                    },
                ))
                .child(remove(format!("cos-srv-quitar-{i}"), this, move |c| {
                    if i < c.services.len() {
                        c.services.remove(i);
                    }
                }))
        }))
        .child(add("cos-srv-mas", "Servicio", can, this, |c| {
            c.services.push(Service {
                name: "Agua".into(),
                unit: "L".into(),
                ..Service::default()
            })
        }))
        .into_any_element()
}

pub(super) fn overheads(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .children(c.overheads.iter().enumerate().map(|(i, o)| {
            let every = {
                let this = this.clone();
                Select::new(
                    format!("cos-ind-cada-{i}"),
                    Every::ALL.map(|e| Choice::new(format!("{e:?}"), e.label())),
                )
                .selected(format!("{:?}", o.every))
                .on_change(move |v, _, cx| {
                    let every = Every::ALL
                        .into_iter()
                        .find(|e| format!("{e:?}") == v.as_ref())
                        .unwrap_or_default();
                    this.update(cx, |w, cx| {
                        w.cost_edit(|c| {
                            if let Some(x) = c.overheads.get_mut(i) {
                                x.every = every
                            }
                        });
                        cx.notify();
                    })
                })
            };
            row(cx)
                .child(text(
                    format!("cos-ind-{i}"),
                    "Concepto",
                    &o.name,
                    this,
                    move |c, t| {
                        if let Some(x) = c.overheads.get_mut(i) {
                            x.name = t
                        }
                    },
                ))
                .child(rate(
                    format!("cos-ind-m-{i}"),
                    "Monto",
                    "",
                    "Renta, depreciación o seguro; se prorratea por las horas que se costean.",
                    &o.amount,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.overheads.get_mut(i) {
                            x.amount = r
                        }
                    },
                ))
                .child(div().min_w(gpui::px(130.0)).child(every))
                .child(remove(format!("cos-ind-quitar-{i}"), this, move |c| {
                    if i < c.overheads.len() {
                        c.overheads.remove(i);
                    }
                }))
        }))
        .child(add("cos-ind-mas", "Indirecto", can, this, |c| {
            c.overheads.push(Overhead {
                name: "Renta".into(),
                ..Overhead::default()
            })
        }))
        .into_any_element()
}
