//! Materiales: avisos, existencias por material, lotes con su inspección, recepción paso a paso
//! y ajustes o devoluciones con motivo. El historial con filtro está en el panel inferior
//! («Movimientos»).

use brew_core::materials::{Inspection, InventoryCommand};
use brew_core::{Command, LotStatus, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    forms::Input,
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
    tables::Table,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder,
};

use super::store_text::{lot_line, qty};
use super::{act, act_cx};
use crate::app::PlantWindow;
use crate::app::dock::ViewKind;
use crate::app::store_form::{ADJUST, RECEIVE};

fn status_tone(s: LotStatus) -> Tone {
    match s {
        LotStatus::Approved => Tone::Success,
        LotStatus::Quarantine => Tone::Warning,
        LotStatus::Rejected => Tone::Danger,
    }
}

fn step(n: u32, text: &'static str) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(format!("{n}. {text}"))
}

fn field(w: &PlantWindow, key: &str) -> Option<impl IntoElement> {
    w.form.field(key).map(Input::new)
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
    let picked = w.form.material.as_ref().and_then(|m| inv.material(m));
    let choose = inv.materials.iter().fold(Menu::new(), |menu, m| {
        let (this, id) = (this.clone(), m.id.clone());
        menu.item(
            MenuItem::new(format!("{} · {}", m.code, m.name)).on_click(move |_, cx| {
                this.update(cx, |w, cx| {
                    w.form.material = Some(id.clone());
                    cx.notify();
                })
            }),
        )
    });
    let supplier = picked
        .and_then(|m| m.supplier_id.as_ref())
        .and_then(|s| inv.supplier(s))
        .map_or("el primero del catálogo".to_string(), |s| s.name.clone());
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
        .child(Heading::h5("Recepción"))
        .child(step(1, "Material"))
        .child(
            DropdownMenu::new(
                "recibir-material",
                picked.map_or("Elegir material".into(), |m| {
                    format!("{} · {}", m.code, m.name)
                }),
                choose,
            )
            .icon(IconName::Box)
            .variant(ButtonVariant::Outline),
        )
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(format!("Proveedor: {supplier}")),
        )
        .child(step(2, "Documento y lote del proveedor"))
        .children(field(w, RECEIVE[2].0))
        .children(field(w, RECEIVE[1].0))
        .children(field(w, RECEIVE[3].0))
        .child(step(3, "Cantidad y caducidad"))
        .children(field(w, RECEIVE[0].0))
        .children(field(w, RECEIVE[4].0))
        .child(step(4, "Ubicación"))
        .children(field(w, RECEIVE[5].0))
        .child(
            Button::new("recibir", "Recibir (queda en cuarentena)")
                .variant(ButtonVariant::Primary)
                .disabled(!receive_ok)
                .on_click(act_cx(&this, |w, cx| w.receive(cx))),
        )
        .child(Heading::h5("Lotes"))
        .children(lots)
        .child(Heading::h5("Ajuste o devolución"))
        .children(ADJUST.iter().filter_map(|(k, _)| field(w, k)))
        .child(
            div()
                .flex()
                .gap_1()
                .child(
                    Button::new("ajustar", "Ajustar")
                        .variant(ButtonVariant::Secondary)
                        .disabled(!adjust_ok)
                        .on_click(act_cx(&this, |w, cx| w.adjust(false, cx))),
                )
                .child(
                    Button::new("devolver", "Devolver al proveedor")
                        .variant(ButtonVariant::Ghost)
                        .disabled(!adjust_ok)
                        .on_click(act_cx(&this, |w, cx| w.adjust(true, cx))),
                ),
        )
}
