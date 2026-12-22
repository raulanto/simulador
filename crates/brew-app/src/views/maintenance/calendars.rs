//! Calendarios: días laborables, turnos con horario y capacidad, descansos, festivos, y a qué
//! equipos, pasos «Proceso» y roles de mano de obra se aplican.

use brew_core::manufacturing::{Calendar, Manufacturing, Shift, Span, WEEKDAYS, clock};
use brew_core::{ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{num, pick, remove, row, switch, text};
use crate::app::PlantWindow;
use crate::app::maintenance::read_spans;

fn spans(list: &[Span]) -> String {
    list.iter()
        .map(|s| format!("{}-{}", clock(s.start_h), clock(s.end_h)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn one(
    i: usize,
    c: &Calendar,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let name_of = |id: &ElementId| {
        p.equipment(id).map(|e| e.tag.clone()).or_else(|| {
            p.sequences
                .iter()
                .flat_map(|s| &s.steps)
                .find(|s| &s.id == id)
                .map(|s| format!("{} (paso)", s.label))
        })
    };
    let mut candidates: Vec<(String, String)> = p
        .equipment
        .iter()
        .map(|e| (e.id.0.clone(), e.tag.clone()))
        .collect();
    candidates.extend(
        p.sequences
            .iter()
            .flat_map(|s| &s.steps)
            .filter(|s| s.kind == brew_core::sequence::StepKind::Module)
            .map(|s| (s.id.0.clone(), format!("{} (paso)", s.label))),
    );
    let taken = |id: &str| {
        p.manufacturing
            .calendars
            .iter()
            .any(|c| c.members.iter().any(|m| m.0 == id))
    };
    candidates.retain(|(id, _)| !taken(id));
    let mut days = div().flex().flex_wrap().gap_2();
    for (d, label) in WEEKDAYS.iter().enumerate() {
        days = days.child(switch(
            format!("mt-k-{i}-dia-{d}"),
            &label[..3],
            c.days[d],
            can,
            this,
            move |m, v| {
                if let Some(c) = m.calendars.get_mut(i) {
                    c.days[d] = v
                }
            },
        ));
    }
    let shifts = c.shifts.iter().enumerate().map(|(j, s)| {
        div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap_3()
            .child(text(
                format!("mt-k-{i}-t-{j}"),
                "Turno",
                &s.name,
                this,
                move |m, t| {
                    if let Some(s) = m.calendars.get_mut(i).and_then(|c| c.shifts.get_mut(j)) {
                        s.name = t
                    }
                },
            ))
            .child(num(
                format!("mt-k-{i}-ini-{j}"),
                "Desde",
                "h",
                "Hora en que empieza (0 a 24).",
                s.span.start_h,
                this,
                move |m, v| {
                    if let Some(s) = m.calendars.get_mut(i).and_then(|c| c.shifts.get_mut(j)) {
                        s.span.start_h = v
                    }
                },
            ))
            .child(num(
                format!("mt-k-{i}-fin-{j}"),
                "Hasta",
                "h",
                "Si es menor que «Desde», cruza la medianoche.",
                s.span.end_h,
                this,
                move |m, v| {
                    if let Some(s) = m.calendars.get_mut(i).and_then(|c| c.shifts.get_mut(j)) {
                        s.span.end_h = v
                    }
                },
            ))
            .child(num(
                format!("mt-k-{i}-cap-{j}"),
                "Capacidad",
                "",
                "Recursos o personas a la vez en este turno (como Arena Schedules).",
                f64::from(s.capacity),
                this,
                move |m, v| {
                    if let Some(s) = m.calendars.get_mut(i).and_then(|c| c.shifts.get_mut(j)) {
                        s.capacity = v.max(0.0).round() as u32
                    }
                },
            ))
            .child(remove(format!("mt-k-{i}-quitar-{j}"), this, move |m| {
                if let Some(c) = m.calendars.get_mut(i)
                    && j < c.shifts.len()
                {
                    c.shifts.remove(j);
                }
            }))
    });
    let add_shift = {
        let this = this.clone();
        Button::new(format!("mt-k-{i}-turno-mas"), "Turno")
            .icon(IconName::Plus)
            .variant(ButtonVariant::Ghost)
            .disabled(!can)
            .on_click(move |_, _, cx| {
                this.update(cx, |w, cx| {
                    w.mfg_edit(|m| {
                        if let Some(c) = m.calendars.get_mut(i) {
                            c.shifts.push(Shift {
                                name: "Vespertino".into(),
                                span: Span {
                                    start_h: 15.0,
                                    end_h: 23.0,
                                },
                                capacity: 1,
                            })
                        }
                    });
                    cx.notify();
                })
            })
    };
    let members = c.members.iter().enumerate().map(|(j, id)| {
        div()
            .flex()
            .items_center()
            .gap_1()
            .px_2()
            .rounded_md()
            .bg(colors.surface)
            .text_xs()
            .child(name_of(id).unwrap_or_else(|| id.0.clone()))
            .child(remove(format!("mt-k-{i}-m-{j}"), this, move |m| {
                if let Some(c) = m.calendars.get_mut(i)
                    && j < c.members.len()
                {
                    c.members.remove(j);
                }
            }))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .py_2()
        .border_b_1()
        .border_color(colors.border)
        .child(
            row(cx)
                .child(text(
                    format!("mt-k-{i}-nombre"),
                    "Calendario",
                    &c.name,
                    this,
                    move |m, t| {
                        if let Some(c) = m.calendars.get_mut(i) {
                            c.name = t
                        }
                    },
                ))
                .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                    "{} h por semana",
                    crate::views::format::number(c.weekly_hours())
                )))
                .child(remove(format!("mt-k-{i}-quitar"), this, move |m| {
                    if i < m.calendars.len() {
                        m.calendars.remove(i);
                    }
                })),
        )
        .child(days)
        .children(shifts)
        .child(add_shift)
        .child(
            row(cx)
                .child(text(
                    format!("mt-k-{i}-desc"),
                    "Descansos (13-14, 18:30-19)",
                    &spans(&c.breaks),
                    this,
                    move |m, t| {
                        if let Some(c) = m.calendars.get_mut(i) {
                            c.breaks = read_spans(&t)
                                .into_iter()
                                .map(|(start_h, end_h)| Span { start_h, end_h })
                                .collect()
                        }
                    },
                ))
                .child(text(
                    format!("mt-k-{i}-fest"),
                    "Festivos (día de la simulación: 1, 15)",
                    &c.holidays
                        .iter()
                        .map(|d| (d + 1).to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                    this,
                    move |m, t| {
                        if let Some(c) = m.calendars.get_mut(i) {
                            c.holidays = t
                                .split([',', ';', ' '])
                                .filter_map(|x| x.trim().parse::<u32>().ok())
                                .filter(|d| *d > 0)
                                .map(|d| d - 1)
                                .collect()
                        }
                    },
                ))
                .child(text(
                    format!("mt-k-{i}-roles"),
                    "Roles de mano de obra (de Costos)",
                    &c.roles.join(", "),
                    this,
                    move |m, t| {
                        if let Some(c) = m.calendars.get_mut(i) {
                            c.roles = t
                                .split(',')
                                .map(|r| r.trim().to_string())
                                .filter(|r| !r.is_empty())
                                .collect()
                        }
                    },
                )),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap_2()
                .children(members)
                .child(pick(
                    format!("mt-k-{i}-m-mas"),
                    "+ Equipo o paso",
                    candidates,
                    "",
                    can,
                    this,
                    move |m, v| {
                        if let Some(c) = m.calendars.get_mut(i) {
                            c.members.push(ElementId::new(v))
                        }
                    },
                )),
        )
        .into_any_element()
}

pub(super) fn calendars(
    m: &Manufacturing,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let add = {
        let this = this.clone();
        let id = m.next_id("cal");
        Button::new("mt-k-mas", "Calendario")
            .icon(IconName::Plus)
            .variant(ButtonVariant::Ghost)
            .disabled(!can)
            .on_click(move |_, _, cx| {
                let id = id.clone();
                this.update(cx, |w, cx| {
                    w.mfg_edit(|m| m.calendars.push(Calendar::office(id, "Lunes a viernes")));
                    cx.notify();
                })
            })
    };
    div()
        .flex()
        .flex_col()
        .children(
            m.calendars
                .iter()
                .enumerate()
                .map(|(i, c)| one(i, c, plant, can, this, cx)),
        )
        .child(add)
        .into_any_element()
}
