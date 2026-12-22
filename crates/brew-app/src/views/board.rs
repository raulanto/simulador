//! Tablero: cada equipo con su estado, sus lecturas y el botón para operarlo, o el motivo
//! por el que no se puede.

use brew_core::{EquipmentState, Mode, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::Badge,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use super::{act, readout};
use crate::app::PlantWindow;
use crate::theme::state_tone;

pub fn board(plant: &Plant, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let operable = plant.project.mode == Mode::Test;
    let rows = plant.project.equipment.iter().map(|e| {
        let blocked = plant.interlock_status(&e.id).err();
        let (label, enabled) = match e.state {
            EquipmentState::On => ("Apagar", true),
            EquipmentState::Fault => ("Restablecer", true),
            EquipmentState::Blocked => ("Bloqueado", false),
            EquipmentState::Pending => ("Retirar solicitud", true),
            EquipmentState::Off => ("Encender", blocked.is_none()),
            EquipmentState::Maintenance => ("En mantenimiento", false),
            EquipmentState::OffShift => ("Fuera de turno", false),
        };
        let (id, state, pick) = (e.id.clone(), e.state, e.id.clone());
        let why = match e.state {
            EquipmentState::Off | EquipmentState::Blocked => blocked,
            _ => None,
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new(format!("ver-{}", e.id), e.tag.clone())
                            .variant(ButtonVariant::Ghost)
                            .on_click(act(&this, move |w| w.selected = Some(pick.clone()))),
                    )
                    .child(Badge::new(e.state.label()).tone(state_tone(e.state)).dot())
                    .child(div().flex_1())
                    .child(
                        Button::new(format!("operar-{}", e.id), label)
                            .variant(ButtonVariant::Secondary)
                            .disabled(!enabled || !operable)
                            .on_click(act(&this, move |w| w.toggle_equipment(id.clone(), state))),
                    ),
            )
            .children(
                readout::equipment_readings(plant, &e.id).map(|r| div().pl_3().text_sm().child(r)),
            )
            .children(why.map(|r| div().pl_3().text_xs().text_color(colors.fg_muted).child(r)))
    });
    div()
        .id("tablero")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .children(rows)
}
