//! La fila de un lote de material con su inspección, que usan las pestañas de Materiales y Lotes.

use brew_core::materials::{Inspection, InventoryCommand};
use brew_core::{Command, ElementId, LotStatus, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder,
};

use super::act;
use super::store_text::lot_line;
use crate::app::PlantWindow;
use crate::app::store_form::Sheet;

pub(crate) fn status_tone(s: LotStatus) -> Tone {
    match s {
        LotStatus::Approved => Tone::Success,
        LotStatus::Quarantine => Tone::Warning,
        LotStatus::Rejected => Tone::Danger,
    }
}

/// Un lote de material: estado, datos, ubicación y, en cuarentena, Aprobar y Rechazar; con
/// `more`, también Traspasar o ajustar y Trazar.
pub(crate) fn lot_row(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    lot: &ElementId,
    more: bool,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let Some(l) = p.inventory.lot(lot) else {
        return div().into_any_element();
    };
    let inspect_ok = plant.can(&w.user, Permission::InspectMaterial);
    let adjust_ok = plant.can(&w.user, Permission::AdjustInventory);
    let quarantine = l.status == LotStatus::Quarantine;
    let inspect = |key: &str, label: &'static str, result: Inspection| {
        let lot_id = l.id.clone();
        Button::new(format!("{key}-{}", l.id), label)
            .variant(ButtonVariant::Ghost)
            .disabled(!inspect_ok)
            .on_click(act(this, move |w| {
                w.run(Command::Inventory(InventoryCommand::Inspect {
                    lot_id: lot_id.clone(),
                    result,
                    notes: String::new(),
                }))
            }))
    };
    let (adjust, trace) = (l.id.clone(), l.id.0.clone());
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
                    Badge::new(l.status.label())
                        .tone(status_tone(l.status))
                        .dot(),
                )
                .child(div().flex_1().min_w_0().text_sm().child(lot_line(p, &l.id))),
        )
        .when(quarantine || more, |row| {
            row.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .pl_3()
                    .when(quarantine, |d| {
                        d.child(inspect("aprobar", "Aprobar", Inspection::Approved))
                            .child(inspect("rechazar", "Rechazar", Inspection::Rejected))
                    })
                    .when(more, |d| {
                        d.child(
                            Button::new(format!("traspasar-{}", l.id), "Traspasar o ajustar")
                                .variant(ButtonVariant::Ghost)
                                .disabled(!adjust_ok)
                                .on_click(super::act_cx(this, move |w, cx| {
                                    w.adjust_lot(&adjust, cx)
                                })),
                        )
                        .child(
                            Button::new(format!("trazar-{}", l.id), "Trazar")
                                .variant(ButtonVariant::Ghost)
                                .on_click(act(this, move |w| {
                                    w.form.pages.trace = Some(trace.clone());
                                    w.open_page(Sheet::LotsPage);
                                })),
                        )
                    }),
            )
        })
        .into_any_element()
}
