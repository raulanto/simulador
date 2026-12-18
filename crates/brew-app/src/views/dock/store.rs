//! Vistas del panel inferior de la fase 1d: historial de movimientos con filtro, KPIs del lote
//! y solicitudes de autorización.

use brew_core::Plant;
use ely_gpui_component::{
    forms::Input,
    primitives::{Icon, IconName},
    tables::Table,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;
use crate::app::dock::Tab;
use crate::app::session::clock;
use crate::views::store_text::{kpi_lines, material_name, qty, unit};
use crate::views::{kpi_cards, request_list};

/// Movimientos inmutables, del más nuevo al más viejo; el filtro busca en todas las columnas.
pub fn movements(plant: &Plant, t: &Tab, cx: &App) -> impl IntoElement {
    let p = &plant.project;
    let inv = &p.inventory;
    let query = t
        .fields
        .as_ref()
        .map(|f| f.text.read(cx).text().to_lowercase())
        .unwrap_or_default();
    let mut table = Table::new([
        "#",
        "Tipo",
        "Lote",
        "Material",
        "Cantidad",
        "Lote prod.",
        "Etapa",
        "Motivo",
        "Usuario",
        "t",
    ]);
    for m in inv.movements().iter().rev() {
        let material = inv.lot(&m.lot_id).map(|l| l.material_id.clone());
        let name = material
            .as_ref()
            .map_or(String::new(), |id| material_name(p, id));
        let u = material.as_ref().map_or("", |id| unit(p, id));
        let batch = m
            .batch_id
            .as_ref()
            .and_then(|b| p.batch(b))
            .map_or(String::new(), |b| b.code.clone());
        let cells = [
            m.seq.to_string(),
            m.kind.label().to_string(),
            m.lot_id.0.clone(),
            name,
            format!("{} {u}", qty(m.quantity)),
            batch,
            m.stage.map_or(String::new(), |s| s.code().to_string()),
            m.reason.clone(),
            p.user(&m.user).map_or(m.user.0.clone(), |u| u.name.clone()),
            clock(m.sim_time_s),
        ];
        if query.is_empty() || cells.iter().any(|c| c.to_lowercase().contains(&query)) {
            table = table.row(cells.map(|c| div().child(c)));
        }
    }
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .children(t.fields.as_ref().map(|f| {
            Input::new(&f.text)
                .prefix(Icon::new(IconName::Search))
                .clearable()
        }))
        .child(
            div()
                .id(("movimientos", t.id as usize))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(table),
        )
}

/// KPIs del lote abierto en vivo; si no hay, los del último cerrado.
pub fn kpis(plant: &Plant, t: &Tab, cx: &App) -> impl IntoElement {
    let p = &plant.project;
    let batch = p
        .open_batch()
        .or_else(|| p.batches.iter().rev().find(|b| b.kpis.is_some()));
    let body = match batch {
        None => div()
            .text_sm()
            .text_color(cx.theme().colors.fg_muted)
            .child("Aún no hay lotes de producción."),
        Some(b) => {
            let k = plant.kpis(&b.id).unwrap_or_default();
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(format!(
                    "{} · {}",
                    b.code,
                    b.status.label()
                )))
                .child(kpi_cards(plant, &b.id))
                .child(div().flex().flex_col().text_sm().children(kpi_lines(p, &k)))
        }
    };
    div()
        .id(("kpis", t.id as usize))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(body)
}

pub fn requests(
    w: &PlantWindow,
    plant: &Plant,
    t: &Tab,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    div()
        .id(("solicitudes", t.id as usize))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(request_list(w, plant, this.clone(), cx))
}
