//! Sección «Interbloqueos»: la lista con su estado en vivo (OK, en retardo, disparado,
//! enclavado, en bypass), filtrable por equipo y estado, con rearmar, terminar el puenteo y
//! abrir cada uno en su pestaña; y el botón para crear uno nuevo.

use brew_core::{InterlockCommand, InterlockStatus, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    data_display::Badge,
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;
use crate::app::rules_form::StateFilter;
use crate::views::rules::{menu, status_tone};
use crate::views::{act, act_cx};

fn matches(filter: StateFilter, s: &InterlockStatus) -> bool {
    match filter {
        StateFilter::All => true,
        StateFilter::Ok => matches!(s, InterlockStatus::Ok | InterlockStatus::Pending(_)),
        StateFilter::Tripped => {
            matches!(
                s,
                InterlockStatus::Tripped(_) | InterlockStatus::Latched { .. }
            )
        }
        StateFilter::Bypassed => matches!(s, InterlockStatus::Bypassed),
    }
}

pub fn interlocks(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let p = &plant.project;
    let muted = cx.theme().colors.fg_muted;
    let f = &w.form.rules;
    let can_edit = plant.can(&w.user, Permission::EditRules);
    let operate = plant.can(&w.user, Permission::OperateEquipment);
    let bypass = plant.can(&w.user, Permission::BypassInterlocks);
    let equipment = f
        .equipment
        .as_ref()
        .and_then(|id| p.equipment(id))
        .map_or("Todos los equipos".to_string(), |e| e.tag.clone());
    let equipment_menu = menu(
        "il-filtro-equipo",
        equipment,
        std::iter::once((None, "Todos los equipos".to_string())).chain(
            p.equipment
                .iter()
                .filter(|e| p.interlocks.iter().any(|i| i.equipment_id == e.id))
                .map(|e| (Some(e.id.clone()), e.tag.clone())),
        ),
        true,
        &this,
        |w, id, _| w.form.rules.equipment = id,
    );
    let state_menu = menu(
        "il-filtro-estado",
        f.state.label(),
        StateFilter::ALL.iter().map(|s| (*s, s.label().to_string())),
        true,
        &this,
        |w, s, _| w.form.rules.state = s,
    );
    let rows: Vec<_> = p
        .interlocks
        .iter()
        .filter(|il| f.equipment.as_ref().is_none_or(|e| *e == il.equipment_id))
        .map(|il| (il, plant.interlock_state(il)))
        .filter(|(_, s)| matches(f.state, s))
        .map(|(il, state)| {
            let tag = p
                .equipment(&il.equipment_id)
                .map_or("—", |e| e.tag.as_str());
            let (open, reset, end) = (il.id.clone(), il.id.clone(), il.id.clone());
            let ready = matches!(state, InterlockStatus::Latched { ready: true });
            let why = match &state {
                InterlockStatus::Pending(r) | InterlockStatus::Tripped(r) => r.clone(),
                InterlockStatus::Latched { ready } => if *ready {
                    "listo para rearmar"
                } else {
                    "la causa sigue"
                }
                .into(),
                _ => String::new(),
            };
            div()
                .flex()
                .flex_col()
                .gap_1()
                .py_1()
                .border_b_1()
                .border_color(cx.theme().colors.border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(Badge::new(state.label()).tone(status_tone(&state)).dot())
                        .child(
                            Button::new(
                                format!("il-abrir-{}", il.id),
                                format!("{tag} · {}", il.description),
                            )
                            .variant(ButtonVariant::Ghost)
                            .full_width()
                            .on_click(act_cx(&this, move |w, cx| {
                                w.open_interlock(Some(open.clone()), cx)
                            })),
                        )
                        .children(ready.then(|| {
                            IconButton::new(format!("il-rearmar-{}", il.id), IconName::RotateCcw)
                                .tooltip("Rearmar")
                                .variant(ButtonVariant::Ghost)
                                .disabled(!operate)
                                .on_click(act(&this, move |w| {
                                    w.interlock_command(InterlockCommand::Reset {
                                        interlock_id: reset.clone(),
                                    })
                                }))
                        }))
                        .children(il.bypass.is_some().then(|| {
                            IconButton::new(format!("il-fin-{}", il.id), IconName::Lock)
                                .tooltip("Terminar el puenteo")
                                .variant(ButtonVariant::Ghost)
                                .disabled(!bypass)
                                .on_click(act(&this, move |w| {
                                    w.interlock_command(InterlockCommand::EndBypass {
                                        interlock_id: end.clone(),
                                    })
                                }))
                        })),
                )
                .children((!why.is_empty()).then(|| div().text_xs().text_color(muted).child(why)))
        })
        .collect();
    let empty = rows.is_empty().then(|| {
        div()
            .text_sm()
            .text_color(muted)
            .child("Ningún interbloqueo con este filtro.")
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .flex_1()
        .min_h_0()
        .child(
            Button::new("il-nuevo", "Nuevo interbloqueo")
                .icon(IconName::Plus)
                .variant(ButtonVariant::Outline)
                .full_width()
                .disabled(!can_edit)
                .on_click(act_cx(&this, |w, cx| w.open_interlock(None, cx))),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(equipment_menu)
                .child(state_menu),
        )
        .child(
            div()
                .id("lista-interbloqueos")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(rows)
                .children(empty),
        )
}
