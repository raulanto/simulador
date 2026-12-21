//! Lotes de producción: crear desde una receta (reserva FEFO), seguir la etapa, cerrar en E9 con
//! KPIs y trazabilidad, o cancelar liberando lo reservado.

use brew_core::{BatchCommand, BatchStatus, Command, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, KpiCard, Statistic, Tone},
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use super::act;
use super::store_text::{batch_lines, kpi_lines, trace_lines};
use crate::app::PlantWindow;
use crate::app::dock::ViewKind;

fn tone(s: BatchStatus) -> Tone {
    match s {
        BatchStatus::Open => Tone::Info,
        BatchStatus::Closed => Tone::Success,
        BatchStatus::Cancelled => Tone::Neutral,
    }
}

pub fn kpi_cards(plant: &Plant, batch: &brew_core::ElementId) -> impl IntoElement {
    let k = plant.kpis(batch).unwrap_or_default();
    let card = |id: &str, label: &str, v: Option<f64>, suffix: &str, icon| {
        KpiCard::new(
            Statistic::new(format!("{id}-{batch}"), label.to_string(), v.unwrap_or(0.0))
                .decimals(1)
                .suffix(suffix.to_string()),
        )
        .icon(icon)
        .caption(if v.is_some() { "" } else { "sin dato todavía" })
    };
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(card(
            "rendimiento",
            "Rendimiento",
            k.yield_pct,
            " %",
            IconName::ChartColumn,
        ))
        .child(card(
            "eficiencia",
            "Eficiencia de macerado",
            k.mash_efficiency_pct,
            " %",
            IconName::Activity,
        ))
        .child(card(
            "energia",
            "Energía",
            Some(k.energy_kwh),
            " kWh",
            IconName::Zap,
        ))
        .child(card(
            "alertas",
            "Alertas",
            Some(k.alerts as f64),
            "",
            IconName::Bell,
        ))
}

pub fn batches(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    // La interfaz solo deshabilita; quien decide es el dominio.
    let can = plant.can(&w.user, brew_core::Permission::ManageBatches);
    let colors = &cx.theme().colors;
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
        .on_click(act(&this, move |w| {
            w.run(Command::Batch(BatchCommand::Create {
                recipe_id: id.clone(),
            }))
        }))
    });
    let actions = open.clone().map(|id| {
        let cancel = id.clone();
        div()
            .flex()
            .gap_1()
            .child(
                Button::new("cerrar-lote", "Cerrar (en E9)")
                    .variant(ButtonVariant::Secondary)
                    .disabled(!can)
                    .on_click(act(&this, move |w| {
                        w.run(Command::Batch(BatchCommand::Close {
                            batch_id: id.clone(),
                        }))
                    })),
            )
            .child(
                Button::new("cancelar-lote", "Cancelar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(&this, move |w| {
                        w.run(Command::Batch(BatchCommand::Cancel {
                            batch_id: cancel.clone(),
                        }))
                    })),
            )
            .child(
                Button::new("ver-kpis", "KPIs en el panel")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(&this, |w| {
                        w.dock.open(ViewKind::Kpis);
                        w.show_bottom = true;
                    })),
            )
    });
    let history = p.batches.iter().rev().map(|b| {
        let recipe = p.recipe(&b.recipe_id).map_or("?", |r| r.name.as_str());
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
    div()
        .id("lotes")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .overflow_y_scroll()
        .child(
            div()
                .text_sm()
                .child(format!("Etapa {}", plant.project.stage_text(plant.stage))),
        )
        .children(create)
        .child(
            div()
                .flex()
                .flex_col()
                .text_sm()
                .children(batch_lines(plant)),
        )
        .children(open.as_ref().map(|id| kpi_cards(plant, id)))
        .children(actions)
        .child(Heading::h5("Historial y trazabilidad"))
        .children(history)
}
