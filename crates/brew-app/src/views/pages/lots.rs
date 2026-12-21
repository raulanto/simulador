//! Pestaña «Lotes»: lotes de producción (crear desde una receta, cerrar en la última etapa con
//! KPIs, cancelar, historial con búsqueda) y lotes de material (filtro por estado y búsqueda,
//! inspección, traspaso), con la trazabilidad del lote elegido en los dos sentidos.

use brew_core::{BatchCommand, Command, LotStatus, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::Badge,
    forms::Input,
    primitives::{Icon, IconName},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::app::dock::ViewKind;
use crate::app::pages::{BATCH_FILTER, LOT_FILTER};
use crate::views::batches::tone;
use crate::views::form;
use crate::views::materials::lot_row;
use crate::views::rules::menu;
use crate::views::store_text::{batch_lines, kpi_lines, lot_line, place, trace_lines};
use crate::views::{act, kpi_cards};

fn search(w: &PlantWindow, key: &'static str) -> impl IntoElement {
    div().w(px(360.0)).children(w.form.field(key).map(|f| {
        Input::new(f)
            .prefix(Icon::new(IconName::Search))
            .clearable()
    }))
}

fn production(w: &PlantWindow, plant: &Plant, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let can = plant.can(&w.user, Permission::ManageBatches);
    let p = &plant.project;
    let open = p.open_batch().map(|b| b.id.clone());
    let create = p.recipes.iter().map(|r| {
        let id = r.id.clone();
        Button::new(
            format!("crear-{}", r.id),
            format!("Crear lote · {}", r.name),
        )
        .variant(ButtonVariant::Primary)
        .disabled(open.is_some())
        .on_click(act(this, move |w| {
            w.run(Command::Batch(BatchCommand::Create {
                recipe_id: id.clone(),
            }))
        }))
    });
    let last = p.stage_text(p.last_stage());
    let actions = open.clone().map(|id| {
        let cancel = id.clone();
        div()
            .flex()
            .flex_wrap()
            .gap_1()
            .child(
                Button::new("cerrar-lote", format!("Cerrar (en {last})"))
                    .variant(ButtonVariant::Secondary)
                    .disabled(!can)
                    .on_click(act(this, move |w| {
                        w.run(Command::Batch(BatchCommand::Close {
                            batch_id: id.clone(),
                        }))
                    })),
            )
            .child(
                Button::new("cancelar-lote", "Cancelar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, move |w| {
                        w.run(Command::Batch(BatchCommand::Cancel {
                            batch_id: cancel.clone(),
                        }))
                    })),
            )
            .child(
                Button::new("ver-kpis", "KPIs en el panel")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(this, |w| {
                        w.dock.open(ViewKind::Kpis);
                        w.show_bottom = true;
                    })),
            )
    });
    let current = form::section(
        "Lote abierto",
        "Se crea en la primera etapa y reserva toda la receta.",
        cx,
    )
    .child(
        div()
            .text_sm()
            .child(format!("Etapa {}", p.stage_text(plant.stage))),
    )
    .child(div().flex().flex_wrap().gap_2().children(create))
    .child(
        div()
            .flex()
            .flex_col()
            .text_sm()
            .children(batch_lines(plant)),
    )
    .children(open.as_ref().map(|id| kpi_cards(plant, id)))
    .children(actions);
    let query = w.form.text(BATCH_FILTER, cx).to_lowercase();
    let history = p
        .batches
        .iter()
        .rev()
        .filter(|b| {
            let recipe = p.recipe(&b.recipe_id).map_or("", |r| r.name.as_str());
            query.is_empty()
                || format!("{} {recipe}", b.code)
                    .to_lowercase()
                    .contains(&query)
        })
        .map(|b| {
            let recipe = p.recipe(&b.recipe_id).map_or("?", |r| r.name.as_str());
            let code = b.code.clone();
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
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(Badge::new(b.status.label()).tone(tone(b.status)).dot())
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(b.code.clone()),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(colors.fg_muted)
                                .child(recipe.to_string()),
                        )
                        .child(
                            Button::new(format!("trazar-{}", b.id), "Trazar")
                                .variant(ButtonVariant::Ghost)
                                .on_click(act(this, move |w| {
                                    w.form.pages.trace = Some(code.clone())
                                })),
                        ),
                )
                .children(b.kpis.as_ref().map(|k| {
                    div()
                        .flex()
                        .flex_col()
                        .pl_3()
                        .text_xs()
                        .children(kpi_lines(p, k))
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .pl_3()
                        .text_xs()
                        .children(trace_lines(p, &b.code)),
                )
        });
    let past = form::section("Historial de producción", "Del más nuevo al más viejo.", cx)
        .child(search(w, BATCH_FILTER))
        .children(history);
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(current)
        .child(past)
        .into_any_element()
}

pub fn lots_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let inv = &p.inventory;
    let s = &w.form.pages;
    let query = w.form.text(LOT_FILTER, cx).to_lowercase();
    let shown: Vec<_> = inv
        .lots
        .iter()
        .rev()
        .filter(|l| s.lot_status.is_none_or(|st| l.status == st))
        .filter(|l| {
            query.is_empty()
                || format!("{} {}", lot_line(p, &l.id), place(p, &l.id))
                    .to_lowercase()
                    .contains(&query)
        })
        .map(|l| lot_row(w, plant, this, &l.id, true, cx))
        .collect();
    let count = shown.len();
    let material = form::section(
        "Lotes de material",
        "Inspección, traspaso o ajuste y trazabilidad de cada lote.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(search(w, LOT_FILTER))
            .child(menu(
                "pag-filtro-estado",
                format!("Estado: {}", s.lot_status.map_or("todos", LotStatus::label)),
                [
                    (None, "Todos".to_string()),
                    (
                        Some(LotStatus::Quarantine),
                        LotStatus::Quarantine.label().into(),
                    ),
                    (
                        Some(LotStatus::Approved),
                        LotStatus::Approved.label().into(),
                    ),
                    (
                        Some(LotStatus::Rejected),
                        LotStatus::Rejected.label().into(),
                    ),
                ],
                true,
                this,
                |w, v, _| w.form.pages.lot_status = v,
            ))
            .child(
                div()
                    .text_sm()
                    .child(format!("{count} de {}", inv.lots.len())),
            ),
    )
    .children(shown);
    let trace = s.trace.clone();
    let traced = form::section(
        "Trazabilidad",
        "De un lote de cerveza a los lotes del proveedor, o de un lote de material a los lotes de producción que lo usaron.",
        cx,
    )
    .child(match &trace {
        None => div().text_sm().child("Elige «Trazar» en un lote."),
        Some(q) => div()
            .flex()
            .flex_col()
            .text_sm()
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(q.clone()))
            .children(trace_lines(p, q)),
    });
    form::page(
        "pagina-lotes",
        "Lotes".into(),
        "Producción y lotes de material, con su trazabilidad.",
        vec![
            Button::new("pag-lotes-recibir", "Recibir material")
                .icon(IconName::Plus)
                .variant(ButtonVariant::Outline)
                .disabled(!plant.can(&w.user, Permission::ReceiveMaterial))
                .on_click(act(this, |w| {
                    w.open_sheet(crate::app::store_form::Sheet::Receive)
                }))
                .into_any_element(),
        ],
        vec![
            super::split("pag-lotes-lista", w, production(w, plant, this, cx), cx),
            traced.into_any_element(),
            material.into_any_element(),
        ],
        cx,
    )
}
