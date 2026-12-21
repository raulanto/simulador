//! Materiales en el panel lateral: un resumen (avisos y contadores) con botones a la pestaña
//! «Materiales» (`pages/materials.rs`) y a las de recibir y ajustar. Aquí también la fila de un
//! lote con su inspección, que usan las pestañas de Materiales y Lotes.

use brew_core::materials::{Inspection, InventoryCommand};
use brew_core::{Command, ElementId, LotStatus, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
};

use super::act;
use super::store_text::lot_line;
use crate::app::PlantWindow;
use crate::app::dock::ViewKind;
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

pub fn materials(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let inv = &plant.project.inventory;
    let warnings = inv.warnings(plant.today());
    let can = |perm| plant.can(&w.user, perm);
    let count = |s: LotStatus| inv.lots.iter().filter(|l| l.status == s).count();
    div()
        .id("materiales")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .overflow_y_scroll()
        .child(
            Button::new("abrir-pagina-materiales", "Abrir Materiales")
                .icon(IconName::Box)
                .variant(ButtonVariant::Primary)
                .on_click(act(&this, |w| w.open_page(Sheet::MaterialsPage))),
        )
        .child(div().text_sm().text_color(colors.fg_muted).child(format!(
            "{} materiales · {} lotes ({} en cuarentena, {} aprobados, {} rechazados)",
            inv.materials.len(),
            inv.lots.len(),
            count(LotStatus::Quarantine),
            count(LotStatus::Approved),
            count(LotStatus::Rejected)
        )))
        .children(
            warnings
                .iter()
                .map(|wn| Badge::new(wn.describe()).tone(Tone::Warning)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("abrir-recibir", "Recibir material")
                        .icon(IconName::Plus)
                        .variant(ButtonVariant::Secondary)
                        .disabled(!can(Permission::ReceiveMaterial))
                        .on_click(act(&this, |w| w.open_sheet(Sheet::Receive))),
                )
                .child(
                    Button::new("abrir-ajuste", "Ajuste, devolución o traspaso")
                        .variant(ButtonVariant::Outline)
                        .disabled(!can(Permission::AdjustInventory))
                        .on_click(act(&this, |w| w.open_sheet(Sheet::Adjust))),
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
                    Button::new("ver-movimientos", "Historial de movimientos")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act(&this, |w| {
                            w.dock.open(ViewKind::Movements);
                            w.show_bottom = true;
                        })),
                ),
        )
}
