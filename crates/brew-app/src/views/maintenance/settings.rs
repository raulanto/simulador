//! Configuración: inicio y técnicos, fallas por equipo, planes de mantenimiento y ciclos
//! ideales. Los calendarios están en `calendars.rs`.

use brew_core::Plant;
use brew_core::manufacturing::{Basis, FailureModel, IdealCycle, Life, Manufacturing, WEEKDAYS};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    layout::Accordion,
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{life, num, pick, remove, row, switch};
use crate::app::PlantWindow;
use crate::app::config_mode::MaintenancePart;

pub(super) fn add(
    id: &'static str,
    label: &'static str,
    can: bool,
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut Manufacturing) + 'static,
) -> AnyElement {
    let this = this.clone();
    Button::new(id, label)
        .icon(IconName::Plus)
        .variant(ButtonVariant::Ghost)
        .disabled(!can)
        .on_click(move |_, _, cx| {
            this.update(cx, |w, cx| {
                w.mfg_edit(|m| f(m));
                cx.notify();
            })
        })
        .into_any_element()
}

/// Equipos para elegir (id, tag).
pub(super) fn equipment(plant: &Plant) -> Vec<(String, String)> {
    plant
        .project
        .equipment
        .iter()
        .map(|e| (e.id.0.clone(), e.tag.clone()))
        .collect()
}

fn general(m: &Manufacturing, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let days = WEEKDAYS
        .iter()
        .enumerate()
        .map(|(i, d)| (i.to_string(), d.to_string()))
        .collect();
    row(cx)
        .child(pick(
            "mt-dia".into(),
            "La simulación empieza el",
            days,
            &m.clock.start_weekday.to_string(),
            can,
            this,
            |m, v| m.clock.start_weekday = v.parse().unwrap_or(0),
        ))
        .child(num(
            "mt-hora".into(),
            "a las",
            "h",
            "Hora del día en t = 0; los turnos se miden desde aquí.",
            m.clock.start_hour,
            this,
            |m, v| m.clock.start_hour = v.clamp(0.0, 23.99),
        ))
        .child(num(
            "mt-tecnicos".into(),
            "Técnicos",
            "",
            "Cuántas reparaciones o preventivos a la vez; 0 es sin límite (empiezan al momento).",
            f64::from(m.technicians),
            this,
            |m, v| m.technicians = v.max(0.0).round() as u32,
        ))
        .into_any_element()
}

fn failures(
    m: &Manufacturing,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let bases: Vec<(String, String)> = Basis::ALL
        .iter()
        .map(|b| (format!("{b:?}"), b.label().to_string()))
        .collect();
    let free: Vec<(String, String)> = equipment(plant)
        .into_iter()
        .filter(|(id, _)| m.failures.iter().all(|f| f.equipment_id.0 != *id))
        .collect();
    let first = free.first().map(|(id, _)| id.clone());
    div()
        .flex()
        .flex_col()
        .children(m.failures.iter().enumerate().map(|(i, f)| {
            let mut r = row(cx)
                .child(pick(
                    format!("mt-f-eq-{i}"),
                    "Equipo",
                    equipment(plant),
                    &f.equipment_id.0,
                    can,
                    this,
                    move |m, v| {
                        if let Some(f) = m.failures.get_mut(i) {
                            f.equipment_id = brew_core::ElementId::new(v)
                        }
                    },
                ))
                .child(pick(
                    format!("mt-f-base-{i}"),
                    "Envejece por",
                    bases.clone(),
                    &format!("{:?}", f.basis),
                    can,
                    this,
                    move |m, v| {
                        if let Some(f) = m.failures.get_mut(i) {
                            f.basis = Basis::ALL
                                .into_iter()
                                .find(|b| format!("{b:?}") == v)
                                .unwrap_or_default()
                        }
                    },
                ));
            r = r.children(life(
                &format!("mt-f-ttf-{i}"),
                "Entre fallas (MTBF)",
                f.basis.unit(),
                f.ttf,
                can,
                this,
                move |m, l| {
                    if let Some(f) = m.failures.get_mut(i) {
                        f.ttf = l
                    }
                },
            ));
            r = r.children(life(
                &format!("mt-f-ttr-{i}"),
                "Reparación (MTTR)",
                "h",
                f.ttr,
                can,
                this,
                move |m, l| {
                    if let Some(f) = m.failures.get_mut(i) {
                        f.ttr = l
                    }
                },
            ));
            r.child(switch(
                format!("mt-f-on-{i}"),
                "Activa",
                f.enabled,
                can,
                this,
                move |m, v| {
                    if let Some(f) = m.failures.get_mut(i) {
                        f.enabled = v
                    }
                },
            ))
            .child(remove(format!("mt-f-quitar-{i}"), this, move |m| {
                if i < m.failures.len() {
                    m.failures.remove(i);
                }
            }))
        }))
        .child(add(
            "mt-f-mas",
            "Falla de un equipo",
            can && first.is_some(),
            this,
            move |m| {
                if let Some(id) = first.clone() {
                    m.failures.push(FailureModel {
                        equipment_id: brew_core::ElementId::new(id),
                        basis: Basis::Operating,
                        ttf: Life::Exponential { mean: 500.0 },
                        ttr: Life::Exponential { mean: 2.0 },
                        enabled: true,
                    })
                }
            },
        ))
        .into_any_element()
}

fn cycles(
    m: &Manufacturing,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let first = plant
        .project
        .equipment
        .iter()
        .find(|e| m.cycles.iter().all(|c| c.equipment_id != e.id))
        .map(|e| e.id.clone());
    div()
        .flex()
        .flex_col()
        .children(m.cycles.iter().enumerate().map(|(i, c)| {
            row(cx)
                .child(pick(
                    format!("mt-c-eq-{i}"),
                    "Equipo",
                    equipment(plant),
                    &c.equipment_id.0,
                    can,
                    this,
                    move |m, v| {
                        if let Some(c) = m.cycles.get_mut(i) {
                            c.equipment_id = brew_core::ElementId::new(v)
                        }
                    },
                ))
                .child(num(
                    format!("mt-c-s-{i}"),
                    "Ciclo ideal",
                    "s por pieza",
                    "El más rápido posible; el rendimiento del OEE se mide contra él.",
                    c.cycle_s,
                    this,
                    move |m, v| {
                        if let Some(c) = m.cycles.get_mut(i) {
                            c.cycle_s = v
                        }
                    },
                ))
                .child(remove(format!("mt-c-quitar-{i}"), this, move |m| {
                    if i < m.cycles.len() {
                        m.cycles.remove(i);
                    }
                }))
        }))
        .child(add(
            "mt-c-mas",
            "Ciclo ideal",
            can && first.is_some(),
            this,
            move |m| {
                if let Some(eq) = first.clone() {
                    m.cycles.push(IdealCycle {
                        equipment_id: eq,
                        cycle_s: 60.0,
                    })
                }
            },
        ))
        .into_any_element()
}

pub(super) fn settings(
    plant: &Plant,
    can: bool,
    advanced: bool,
    first: Option<MaintenancePart>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let m = &plant.project.manufacturing;
    let n = |k: usize| {
        if k == 0 {
            String::new()
        } else {
            format!(" · {k}")
        }
    };
    // El id cambia con lo que se ve: el acordeón recuerda qué está abierto por posición.
    let mut acc = Accordion::new(format!("mt-config-{advanced}-{first:?}")).multiple();
    if first.is_some() {
        acc = acc.first_open();
    }
    for part in crate::app::config_mode::shown(advanced, first) {
        let (title, body): (String, AnyElement) = match part {
            MaintenancePart::General => ("Inicio y técnicos".into(), general(m, can, this, cx)),
            MaintenancePart::Failures => (
                format!("Fallas{}", n(m.failures.len())),
                failures(m, plant, can, this, cx),
            ),
            MaintenancePart::Plans => (
                format!("Planes de mantenimiento{}", n(m.plans.len())),
                super::plans::plans(m, plant, can, this, cx),
            ),
            MaintenancePart::Calendars => (
                format!("Calendarios y turnos{}", n(m.calendars.len())),
                super::calendars::calendars(m, plant, can, this, cx),
            ),
            MaintenancePart::Cycles => (
                format!("Ciclos ideales{}", n(m.cycles.len())),
                cycles(m, plant, can, this, cx),
            ),
        };
        acc = acc.item(crate::views::result_tabs::item(part, title, body, cx));
    }
    acc.into_any_element()
}

/// Nombre corto de cada sección, para el aviso de ajustes avanzados activos.
pub(super) fn label(p: MaintenancePart) -> &'static str {
    match p {
        MaintenancePart::General => "Inicio y técnicos",
        MaintenancePart::Failures => "Fallas",
        MaintenancePart::Plans => "Planes de mantenimiento",
        MaintenancePart::Calendars => "Calendarios y turnos",
        MaintenancePart::Cycles => "Ciclos ideales",
    }
}
