//! Materiales: avisos, existencias por material y lotes con su inspección. La recepción paso a
//! paso y los ajustes o devoluciones con motivo se hacen en su pestaña de documento (`store_forms.rs`). El historial con filtro está en el panel inferior
//! («Movimientos»).

use brew_core::materials::{Inspection, InventoryCommand};
use brew_core::{Command, LotStatus, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    primitives::IconName,
    tables::Table,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder,
};

use super::act;
use super::store_text::{lot_line, qty};
use crate::app::PlantWindow;
use crate::app::dock::ViewKind;
use crate::app::store_form::Sheet;

fn status_tone(s: LotStatus) -> Tone {
    match s {
        LotStatus::Approved => Tone::Success,
        LotStatus::Quarantine => Tone::Warning,
        LotStatus::Rejected => Tone::Danger,
    }
}

pub fn materials(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let inv = &p.inventory;
    let warnings = inv.warnings(plant.today());
    let can = |perm| plant.can(&w.user, perm);
    let (inspect_ok, adjust_ok) = (
        can(Permission::InspectMaterial),
        can(Permission::AdjustInventory),
    );
    let receive_ok = can(Permission::ReceiveMaterial);
    let mut table = Table::new(["Material", "Disponible", "Reorden"]);
    for m in &inv.materials {
        let u = m.unit.symbol();
        let low = inv.available_of(&m.id) < m.reorder_point;
        table = table.row([
            div().child(format!("{} · {}", m.code, m.name)),
            div()
                .when(low, |d| d.text_color(colors.warning))
                .child(format!(
                    "{} de {} {u}",
                    qty(inv.available_of(&m.id)),
                    qty(inv.on_hand_of(&m.id))
                )),
            div().child(format!("{} {u}", qty(m.reorder_point))),
        ]);
    }
    let lots = inv.lots.iter().rev().map(|l| {
        let quarantine = l.status == LotStatus::Quarantine;
        let inspect = |key: &str, label: &'static str, result: Inspection| {
            let lot_id = l.id.clone();
            Button::new(format!("{key}-{}", l.id), label)
                .variant(ButtonVariant::Ghost)
                .disabled(!inspect_ok)
                .on_click(act(&this, move |w| {
                    w.run(Command::Inventory(InventoryCommand::Inspect {
                        lot_id: lot_id.clone(),
                        result,
                        notes: String::new(),
                    }))
                }))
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
                        Badge::new(l.status.label())
                            .tone(status_tone(l.status))
                            .dot(),
                    )
                    .child(div().flex_1().min_w_0().text_sm().child(lot_line(p, &l.id))),
            )
            .when(quarantine, |row| {
                row.child(
                    div()
                        .flex()
                        .gap_1()
                        .pl_3()
                        .child(inspect("aprobar", "Aprobar", Inspection::Approved))
                        .child(inspect("rechazar", "Rechazar", Inspection::Rejected)),
                )
            })
    });
    div()
        .id("materiales")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .overflow_y_scroll()
        .children(
            warnings
                .iter()
                .map(|wn| Badge::new(wn.describe()).tone(Tone::Warning)),
        )
        .child(table)
        .child(
            Button::new("ver-movimientos", "Historial de movimientos")
                .variant(ButtonVariant::Ghost)
                .on_click(act(&this, |w| {
                    w.dock.open(ViewKind::Movements);
                    w.show_bottom = true;
                })),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("abrir-recibir", "Recibir material")
                        .icon(IconName::Plus)
                        .variant(ButtonVariant::Primary)
                        .disabled(!receive_ok)
                        .on_click(act(&this, |w| w.open_sheet(Sheet::Receive))),
                )
                .child(
                    Button::new("abrir-almacenes", "Almacenes y ubicaciones")
                        .variant(ButtonVariant::Outline)
                        .on_click(super::act_cx(&this, |w, cx| w.open_warehouses(cx))),
                )
                .child(
                    Button::new("abrir-clases", "Clases de material")
                        .variant(ButtonVariant::Outline)
                        .on_click(super::act_cx(&this, |w, cx| w.open_classes(cx))),
                )
                .child(
                    Button::new("abrir-ajuste", "Ajuste, devolución o traspaso")
                        .variant(ButtonVariant::Outline)
                        .disabled(!adjust_ok)
                        .on_click(act(&this, |w| w.open_sheet(Sheet::Adjust))),
                ),
        )
        .child(Heading::h5("Lotes"))
        .children(lots)
}
