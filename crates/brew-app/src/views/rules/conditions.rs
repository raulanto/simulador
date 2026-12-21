//! Filas de condiciones del editor de interbloqueos: qué se compara (un sensor con ≥ o ≤ y un
//! valor en su unidad de visualización, o el estado de otro equipo) y el botón para quitarla.

use brew_core::condition::Condition;
use brew_core::{EquipmentState, Plant};
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    forms::Input,
    primitives::IconName,
};
use gpui::{AnyElement, Entity, IntoElement, ParentElement, Styled, div, px};

use super::menu;
use crate::app::PlantWindow;
use crate::app::interlock_edit::CONDITION_KEYS;
use crate::views::act_cx;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    AtLeast,
    AtMost,
    State,
}

const KINDS: [(Kind, &str); 3] = [
    (Kind::AtLeast, "Sensor ≥ valor"),
    (Kind::AtMost, "Sensor ≤ valor"),
    (Kind::State, "Equipo en estado"),
];

fn kind(c: &Condition) -> Option<Kind> {
    match c {
        Condition::SensorAtLeast { .. } => Some(Kind::AtLeast),
        Condition::SensorAtMost { .. } => Some(Kind::AtMost),
        Condition::EquipmentIs { .. } => Some(Kind::State),
        _ => None,
    }
}

/// La condición `c` pasada a otra clase, conservando lo que se pueda.
fn convert(plant: &Plant, c: &Condition, to: Kind) -> Option<Condition> {
    let p = &plant.project;
    let sensor = c
        .sensor()
        .cloned()
        .or_else(|| p.sensors.first().map(|s| s.id.clone()));
    let value = c.value().or_else(|| {
        sensor
            .as_ref()
            .and_then(|id| p.sensor(id))
            .map(|s| s.range.max)
    });
    Some(match to {
        Kind::AtLeast => Condition::SensorAtLeast {
            sensor_id: sensor?,
            value: value?,
        },
        Kind::AtMost => Condition::SensorAtMost {
            sensor_id: sensor?,
            value: value?,
        },
        Kind::State => Condition::EquipmentIs {
            equipment_id: c
                .equipment()
                .cloned()
                .or_else(|| p.equipment.first().map(|e| e.id.clone()))?,
            state: EquipmentState::Off,
        },
    })
}

fn retarget(c: &Condition, id: brew_core::ElementId) -> Condition {
    match c.clone() {
        Condition::SensorAtLeast { value, .. } => Condition::SensorAtLeast {
            sensor_id: id,
            value,
        },
        Condition::SensorAtMost { value, .. } => Condition::SensorAtMost {
            sensor_id: id,
            value,
        },
        Condition::EquipmentIs { state, .. } => Condition::EquipmentIs {
            equipment_id: id,
            state,
        },
        other => other,
    }
}

pub fn rows(
    w: &PlantWindow,
    plant: &Plant,
    conditions: &[Condition],
    can: bool,
    this: &Entity<PlantWindow>,
) -> Vec<AnyElement> {
    let p = &plant.project;
    conditions
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let Some(k) = kind(c) else {
                return div().text_sm().child(format!("{c:?}")).into_any_element();
            };
            let label = KINDS.iter().find(|x| x.0 == k).map_or("", |x| x.1);
            let kinds = menu(
                ("il-clase", i),
                label,
                KINDS.iter().map(|(k, l)| (*k, l.to_string())),
                can,
                this,
                move |w, to, cx| {
                    let Some(new) = w.plant.as_ref().ok().and_then(|plant| {
                        let il = w.form.rules.interlock.as_ref()?;
                        convert(plant, il.conditions.get(i)?, to)
                    }) else {
                        return;
                    };
                    w.change_interlock(cx, |il| il.conditions[i] = new);
                },
            );
            let subjects: Vec<(brew_core::ElementId, String)> = if k == Kind::State {
                p.equipment
                    .iter()
                    .map(|e| (e.id.clone(), e.tag.clone()))
                    .collect()
            } else {
                p.sensors
                    .iter()
                    .map(|s| (s.id.clone(), s.tag.clone()))
                    .collect()
            };
            let subject_id = c.sensor().or(c.equipment());
            let subject = subjects
                .iter()
                .find(|(id, _)| Some(id) == subject_id)
                .map_or("—".to_string(), |(_, t)| t.clone());
            let subject = menu(
                ("il-sujeto", i),
                subject,
                subjects,
                can,
                this,
                move |w, id, cx| {
                    w.change_interlock(cx, |il| {
                        if let Some(c) = il.conditions.get_mut(i) {
                            *c = retarget(c, id);
                        }
                    })
                },
            );
            let target: AnyElement = match c {
                Condition::EquipmentIs { state, .. } => menu(
                    ("il-estado", i),
                    state.label(),
                    EquipmentState::ALL
                        .iter()
                        .map(|s| (*s, s.label().to_string())),
                    can,
                    this,
                    move |w, st, cx| {
                        w.change_interlock(cx, |il| {
                            if let Some(Condition::EquipmentIs { state, .. }) =
                                il.conditions.get_mut(i)
                            {
                                *state = st;
                            }
                        })
                    },
                )
                .into_any_element(),
                _ => {
                    let unit = c
                        .sensor()
                        .and_then(|id| p.sensor(id))
                        .map_or(String::new(), |s| plant.unit_of(s).symbol().to_string());
                    div()
                        .w(px(160.0))
                        .children(
                            w.form
                                .field(CONDITION_KEYS[i])
                                .map(|f| Input::new(f).suffix(unit)),
                        )
                        .into_any_element()
                }
            };
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(kinds)
                .child(subject)
                .child(target)
                .child(
                    IconButton::new(("il-quitar", i), IconName::Trash2)
                        .tooltip("Quitar esta condición")
                        .variant(ButtonVariant::Ghost)
                        .disabled(!can)
                        .on_click(act_cx(this, move |w, cx| {
                            w.change_interlock(cx, |il| {
                                if i < il.conditions.len() {
                                    il.conditions.remove(i);
                                }
                            })
                        })),
                )
                .into_any_element()
        })
        .collect()
}
