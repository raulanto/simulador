//! Planes de mantenimiento preventivo: equipo, disparo, duración y «Hacer ahora».

use brew_core::Plant;
use brew_core::manufacturing::{Manufacturing, PmPlan, Trigger};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{num, pick, remove, row, switch, text};
use crate::app::PlantWindow;

use super::settings::{add, equipment};

pub(super) fn plans(
    m: &Manufacturing,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let triggers: Vec<(String, String)> = [
        ("calendario", "Cada tantas horas de calendario"),
        ("uso", "Cada tantas horas de uso"),
        ("ciclos", "Cada tantos arranques"),
    ]
    .iter()
    .map(|(k, t)| (k.to_string(), t.to_string()))
    .collect();
    let first = plant.project.equipment.first().map(|e| e.id.clone());
    let next = m.next_id("pm");
    div()
        .flex()
        .flex_col()
        .children(m.plans.iter().enumerate().map(|(i, p)| {
            let plan_id = p.id.clone();
            let run = {
                let this = this.clone();
                Button::new(format!("mt-p-hacer-{i}"), "Hacer ahora")
                    .icon(IconName::Play)
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(move |_, _, cx| {
                        let id = plan_id.clone();
                        this.update(cx, |w, cx| {
                            w.mfg_run_plan(id);
                            cx.notify();
                        })
                    })
            };
            row(cx)
                .child(text(
                    format!("mt-p-nombre-{i}"),
                    "Plan",
                    &p.name,
                    this,
                    move |m, t| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.name = t
                        }
                    },
                ))
                .child(pick(
                    format!("mt-p-eq-{i}"),
                    "Equipo",
                    equipment(plant),
                    &p.equipment_id.0,
                    can,
                    this,
                    move |m, v| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.equipment_id = brew_core::ElementId::new(v)
                        }
                    },
                ))
                .child(pick(
                    format!("mt-p-cuando-{i}"),
                    "Cuándo",
                    triggers.clone(),
                    p.trigger.kind(),
                    can,
                    this,
                    move |m, k| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.trigger = Trigger::with(&k, p.trigger.amount())
                        }
                    },
                ))
                .child(num(
                    format!("mt-p-cada-{i}"),
                    "Cada",
                    if matches!(p.trigger, Trigger::Cycles { .. }) {
                        "arranques"
                    } else {
                        "h"
                    },
                    "",
                    p.trigger.amount(),
                    this,
                    move |m, v| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.trigger = Trigger::with(p.trigger.kind(), v)
                        }
                    },
                ))
                .child(num(
                    format!("mt-p-dura-{i}"),
                    "Duración",
                    "h",
                    "Lo que tarda un técnico.",
                    p.duration_h,
                    this,
                    move |m, v| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.duration_h = v
                        }
                    },
                ))
                .child(switch(
                    format!("mt-p-detiene-{i}"),
                    "Detiene el equipo",
                    p.stops,
                    can,
                    this,
                    move |m, v| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.stops = v
                        }
                    },
                ))
                .child(switch(
                    format!("mt-p-renueva-{i}"),
                    "Lo deja como nuevo",
                    p.renews,
                    can,
                    this,
                    move |m, v| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.renews = v
                        }
                    },
                ))
                .child(switch(
                    format!("mt-p-on-{i}"),
                    "Activo",
                    p.enabled,
                    can,
                    this,
                    move |m, v| {
                        if let Some(p) = m.plans.get_mut(i) {
                            p.enabled = v
                        }
                    },
                ))
                .child(run)
                .child(remove(format!("mt-p-quitar-{i}"), this, move |m| {
                    if i < m.plans.len() {
                        m.plans.remove(i);
                    }
                }))
        }))
        .child(add(
            "mt-p-mas",
            "Plan de mantenimiento",
            can && first.is_some(),
            this,
            move |m| {
                if let Some(eq) = first.clone() {
                    m.plans.push(PmPlan {
                        id: next.clone(),
                        name: "Revisión".into(),
                        equipment_id: eq,
                        trigger: Trigger::default(),
                        duration_h: 1.0,
                        stops: true,
                        renews: true,
                        enabled: true,
                    })
                }
            },
        ))
        .into_any_element()
}
