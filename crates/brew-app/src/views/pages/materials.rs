//! Pestaña «Materiales»: avisos, tabla de materiales con búsqueda y filtro por clase, y el
//! detalle del elegido (datos, clase, sus lotes y sus movimientos). Recibir, ajustar o
//! traspasar, almacenes, clases y el historial se abren desde la barra de la pestaña.

use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    forms::Input,
    primitives::{Icon, IconName},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use crate::app::PlantWindow;
use crate::app::dock::ViewKind;
use crate::app::pages::MAT_FILTER;
use crate::app::store_form::Sheet;
use crate::views::form;
use crate::views::materials::lot_row;
use crate::views::rules::menu;
use crate::views::store_text::qty;
use crate::views::{act, act_cx};

const COLUMNS: [(&str, f32); 7] = [
    ("Código", 110.0),
    ("Nombre", 220.0),
    ("Clase", 150.0),
    ("Disponible", 130.0),
    ("Existencia", 130.0),
    ("Reorden", 110.0),
    ("Lotes", 70.0),
];

fn actions(w: &PlantWindow, plant: &Plant, this: &Entity<PlantWindow>) -> Vec<AnyElement> {
    let can = |perm| plant.can(&w.user, perm);
    vec![
        Button::new("pag-recibir", "Recibir material")
            .icon(IconName::Plus)
            .variant(ButtonVariant::Primary)
            .disabled(!can(Permission::ReceiveMaterial))
            .on_click(act(this, |w| w.open_sheet(Sheet::Receive)))
            .into_any_element(),
        Button::new("pag-ajuste", "Ajuste, devolución o traspaso")
            .variant(ButtonVariant::Outline)
            .disabled(!can(Permission::AdjustInventory))
            .on_click(act(this, |w| w.open_sheet(Sheet::Adjust)))
            .into_any_element(),
        Button::new("pag-almacenes", "Almacenes y ubicaciones")
            .variant(ButtonVariant::Outline)
            .on_click(act_cx(this, |w, cx| w.open_warehouses(cx)))
            .into_any_element(),
        Button::new("pag-clases", "Clases de material")
            .variant(ButtonVariant::Outline)
            .on_click(act_cx(this, |w, cx| w.open_classes(cx)))
            .into_any_element(),
        Button::new("pag-movimientos", "Historial de movimientos")
            .variant(ButtonVariant::Ghost)
            .on_click(act(this, |w| {
                w.dock.open(ViewKind::Movements);
                w.show_bottom = true;
            }))
            .into_any_element(),
    ]
}

pub fn materials_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let inv = &p.inventory;
    let s = &w.form.pages;
    let query = w.form.text(MAT_FILTER, cx).to_lowercase();
    let class_name = |id: Option<&brew_core::ElementId>| {
        id.and_then(|c| inv.class(c))
            .map_or("sin clase".to_string(), |c| c.name.clone())
    };
    let rows: Vec<_> = inv
        .materials
        .iter()
        .filter(|m| {
            s.class
                .as_ref()
                .is_none_or(|c| m.class.as_ref() == c.as_ref())
        })
        .filter(|m| {
            s.warehouse.as_ref().is_none_or(|wh| {
                let Some(store) = inv.warehouses.iter().find(|x| &x.id == wh) else {
                    return true;
                };
                inv.lots.iter().any(|l| {
                    l.material_id == m.id
                        && inv.on_hand(&l.id) > 0.0
                        && inv
                            .location_of(&l.id)
                            .is_some_and(|at| store.locations.iter().any(|x| x.id == at))
                })
            })
        })
        .filter(|m| {
            let supplier = m
                .supplier_id
                .as_ref()
                .and_then(|id| inv.supplier(id))
                .map_or("", |s| s.name.as_str());
            query.is_empty()
                || format!("{} {} {supplier}", m.code, m.name)
                    .to_lowercase()
                    .contains(&query)
        })
        .collect();
    let head = COLUMNS
        .iter()
        .map(|(name, width)| div().w(px(*width)).flex_none().px_2().child(*name));
    let lines =
        rows.iter().map(|m| {
            let u = m.unit.symbol();
            let low = inv.available_of(&m.id) < m.reorder_point;
            let picked = s.material.as_ref() == Some(&m.id);
            let id = m.id.clone();
            let this2 = this.clone();
            let cells = [
                m.code.clone(),
                m.name.clone(),
                class_name(m.class.as_ref()),
                format!("{} {u}", qty(inv.available_of(&m.id))),
                format!("{} {u}", qty(inv.on_hand_of(&m.id))),
                format!("{} {u}", qty(m.reorder_point)),
                inv.lots_of(&m.id).count().to_string(),
            ];
            div()
                .id(gpui::SharedString::from(format!("mat-{}", m.id)))
                .flex()
                .items_center()
                .py_1()
                .border_b_1()
                .border_color(colors.border)
                .text_sm()
                .when(picked, |d| d.bg(colors.surface))
                .hover(|d| d.bg(colors.surface))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    let id = id.clone();
                    this2.update(cx, |w, cx| {
                        w.form.pages.material = Some(id);
                        cx.notify();
                    });
                })
                .children(cells.into_iter().zip(COLUMNS).enumerate().map(
                    |(i, (text, (_, width)))| {
                        div()
                            .w(px(width))
                            .flex_none()
                            .px_2()
                            .truncate()
                            .when(i == 3 && low, |d| d.text_color(colors.warning))
                            .child(text)
                    },
                ))
        });
    let warnings = inv.warnings(plant.today());
    let count = |st: brew_core::LotStatus| inv.lots.iter().filter(|l| l.status == st).count();
    let alerts = form::section("Avisos", "Reorden y caducidad.", cx)
        .child(div().text_sm().text_color(colors.fg_muted).child(format!(
            "{} materiales · {} lotes ({} en cuarentena, {} aprobados, {} rechazados)",
            inv.materials.len(),
            inv.lots.len(),
            count(brew_core::LotStatus::Quarantine),
            count(brew_core::LotStatus::Approved),
            count(brew_core::LotStatus::Rejected)
        )))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(
                    warnings
                        .iter()
                        .map(|wn| Badge::new(wn.describe()).tone(Tone::Warning)),
                )
                .when(warnings.is_empty(), |d| d.child("Sin avisos.")),
        );
    let filters = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(
            div()
                .w(px(360.0))
                .children(w.form.field(MAT_FILTER).map(|f| {
                    Input::new(f)
                        .prefix(Icon::new(IconName::Search))
                        .clearable()
                })),
        )
        .child(menu(
            "pag-filtro-clase",
            format!(
                "Clase: {}",
                match &s.class {
                    None => "todas".to_string(),
                    Some(c) => class_name(c.as_ref()),
                }
            ),
            [
                (None, "Todas".to_string()),
                (Some(None), "Sin clase".to_string()),
            ]
            .into_iter()
            .chain(
                inv.classes
                    .iter()
                    .map(|c| (Some(Some(c.id.clone())), c.name.clone())),
            ),
            true,
            this,
            |w, v, _| w.form.pages.class = v,
        ))
        .when(!inv.warehouses.is_empty(), |d| {
            d.child(menu(
                "pag-filtro-almacen",
                format!(
                    "Almacén: {}",
                    s.warehouse
                        .as_ref()
                        .and_then(|id| inv.warehouses.iter().find(|x| &x.id == id))
                        .map_or("todos".to_string(), |x| x.name.clone())
                ),
                std::iter::once((None, "Todos".to_string())).chain(
                    inv.warehouses
                        .iter()
                        .map(|x| (Some(x.id.clone()), format!("{} – {}", x.code, x.name))),
                ),
                true,
                this,
                |w, v, _| w.form.pages.warehouse = v,
            ))
        });
    let table = form::section(
        "Materiales",
        "Clic en una fila para ver su detalle y sus lotes.",
        cx,
    )
    .child(filters)
    .child(
        div().id("pag-materiales-tabla").overflow_x_scroll().child(
            div()
                .flex()
                .flex_col()
                .min_w(px(920.0))
                .child(
                    div()
                        .flex()
                        .border_b_1()
                        .border_color(colors.border)
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .children(head),
                )
                .children(lines),
        ),
    );
    let picked = s.material.as_ref().and_then(|id| inv.material(id));
    let detail = match picked {
        None => form::section(
            "Lotes",
            "Todos los lotes; elige un material para ver solo los suyos.",
            cx,
        )
        .children(
            inv.lots
                .iter()
                .rev()
                .map(|l| lot_row(w, plant, this, &l.id, true, cx)),
        )
        .into_any_element(),
        Some(m) => super::material_detail::detail(w, plant, this, m, cx),
    };
    form::page(
        "pagina-materiales",
        "Materiales".into(),
        "Catálogo, existencias, lotes y movimientos del almacén.",
        actions(w, plant, this),
        vec![
            alerts.into_any_element(),
            super::split("pag-materiales-lista", w, table.into_any_element(), cx),
            detail,
        ],
        cx,
    )
}
