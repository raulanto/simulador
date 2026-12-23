//! Mano de obra y recursos (equipos) de la configuración de costos.

use brew_core::Plant;
use brew_core::cost::{CostSettings, Labor, ResourceRate};
use ely_gpui_component::forms::Choice;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{rate, remove, row, text};
use super::settings::add;
use crate::app::PlantWindow;
use crate::views::form;

pub(super) fn labor(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .children(c.labor.iter().enumerate().map(|(i, l)| {
            row(cx)
                .child(text(
                    format!("cos-rol-{i}"),
                    "Turno o rol",
                    &l.role,
                    this,
                    move |c, t| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.role = t
                        }
                    },
                ))
                .child(rate(
                    format!("cos-ops-{i}"),
                    "Operadores",
                    "",
                    "Cuántas personas a la vez.",
                    &l.operators,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.operators = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-hora-{i}"),
                    "Costo por hora",
                    "/h",
                    "Salario por hora de una persona.",
                    &l.per_hour,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.per_hour = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-recargo-{i}"),
                    "Recargo",
                    "%",
                    "Prestaciones e impuestos sobre el salario.",
                    &l.surcharge_pct,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.surcharge_pct = r
                        }
                    },
                ))
                .child(remove(format!("cos-rol-quitar-{i}"), this, move |c| {
                    if i < c.labor.len() {
                        c.labor.remove(i);
                    }
                }))
        }))
        .child(add("cos-rol-mas", "Turno o rol", can, this, |c| {
            c.labor.push(Labor {
                role: format!("Turno {}", c.labor.len() + 1),
                operators: 1.0.into(),
                ..Labor::default()
            })
        }))
        .into_any_element()
}

pub(super) fn resource_row(
    i: Option<usize>,
    r: &ResourceRate,
    name: &str,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let key = i.map_or("def".to_string(), |i| i.to_string());
    fn set(c: &mut CostSettings, i: Option<usize>) -> Option<&mut ResourceRate> {
        match i {
            Some(i) => c.resources.get_mut(i),
            None => Some(&mut c.default_resource),
        }
    }
    row(cx)
        .child(
            div()
                .min_w(gpui::px(140.0))
                .text_sm()
                .child(name.to_string()),
        )
        .child(rate(
            format!("cos-ocupado-{key}"),
            "Ocupado",
            "/h",
            "Por hora encendido (equipo) o atendiendo (paso «Proceso»).",
            &r.busy_per_h,
            plant,
            this,
            move |c, x| {
                if let Some(r) = set(c, i) {
                    r.busy_per_h = x
                }
            },
        ))
        .child(rate(
            format!("cos-ocioso-{key}"),
            "Ocioso",
            "/h",
            "Por hora sin usar: apagado, en falla o esperando.",
            &r.idle_per_h,
            plant,
            this,
            move |c, x| {
                if let Some(r) = set(c, i) {
                    r.idle_per_h = x
                }
            },
        ))
        .child(rate(
            format!("cos-uso-{key}"),
            "Por uso",
            "",
            "Cada arranque del equipo o cada entidad atendida.",
            &r.per_use,
            plant,
            this,
            move |c, x| {
                if let Some(r) = set(c, i) {
                    r.per_use = x
                }
            },
        ))
        .children(i.map(|i| {
            remove(format!("cos-rec-quitar-{i}"), this, move |c| {
                if i < c.resources.len() {
                    c.resources.remove(i);
                }
            })
        }))
        .into_any_element()
}

pub(super) fn resources(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let name = |id: &brew_core::ElementId| {
        p.equipment(id)
            .map(|e| e.tag.clone())
            .or_else(|| {
                p.sequences
                    .iter()
                    .flat_map(|s| &s.steps)
                    .find(|s| &s.id == id)
                    .map(|s| s.label.clone())
            })
            .unwrap_or_else(|| id.0.clone())
    };
    let mut choices: Vec<Choice> = p
        .equipment
        .iter()
        .filter(|e| !c.resources.iter().any(|r| r.resource_id == e.id))
        .map(|e| Choice::new(e.id.0.clone(), e.tag.clone()))
        .collect();
    choices.extend(
        p.sequences
            .iter()
            .flat_map(|s| &s.steps)
            .filter(|s| s.kind == brew_core::sequence::StepKind::Module)
            .filter(|s| !c.resources.iter().any(|r| r.resource_id == s.id))
            .map(|s| Choice::new(s.id.0.clone(), format!("{} (paso)", s.label))),
    );
    let pick = {
        let this = this.clone();
        form::select(
            "cos-rec-nuevo",
            choices,
            Some("+ Tarifas propias de un recurso…"),
            "Todos tienen tarifas propias",
        )
        .disabled(!can)
        .on_change(move |v, _, cx| {
            let id = brew_core::ElementId::new(v.to_string());
            this.update(cx, |w, cx| {
                w.cost_edit(|c| {
                    let base = c.default_resource.clone();
                    c.resources.push(ResourceRate {
                        resource_id: id,
                        ..base
                    })
                });
                cx.notify();
            })
        })
    };
    div()
        .flex()
        .flex_col()
        .child(resource_row(
            None,
            &c.default_resource,
            "Los demás",
            plant,
            this,
            cx,
        ))
        .children(
            c.resources
                .iter()
                .enumerate()
                .map(|(i, r)| resource_row(Some(i), r, &name(&r.resource_id), plant, this, cx)),
        )
        .child(div().pt_2().max_w(gpui::px(360.0)).child(pick))
        .into_any_element()
}
