//! Pestaña «Costos» (ADR 0011): resultados en vivo de la corrida o de un lote, comparación de
//! escenarios con ROI y la configuración de tarifas por secciones.

mod fields;
mod labor;
mod lists;
mod results;
mod scenarios;
mod settings;

use brew_core::{Permission, Plant};
use ely_gpui_component::{
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::costs::report_of;
use crate::views::{form, result_tabs};

pub fn costs_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let can = plant.can(&w.user, Permission::EditCosts);
    let c = &plant.project.costs;
    let report = report_of(plant, &w.costs.scope);
    let mut body: Vec<AnyElement> = Vec::new();
    if !c.note.is_empty() {
        body.push(
            Badge::new(c.note.clone())
                .tone(Tone::Warning)
                .into_any_element(),
        );
    }
    body.push(results::results(w, plant, report.as_ref(), this, cx));
    body.push(scenarios::scenarios(w, report.as_ref(), this, cx));
    let sheet = crate::app::store_form::Sheet::Costs;
    let advanced = w.config_ui.is_advanced(sheet);
    let facts = crate::app::guide::Facts::of(w, plant);
    let first = crate::app::config_mode::missing_cost(&facts);
    let problems = brew_core::cost::problems(&plant.project, c);
    let mut config = form::section(
        "Tarifas",
        "Cada tarifa es un número o una fórmula (=…). Los cambios se guardan al salir del campo y se deshacen con Ctrl+Z.",
        cx,
    );
    if !can {
        config = config.child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Solo quien tiene «Ver y editar costos» puede cambiarlas."),
        );
    }
    config = config
        .children(
            problems
                .into_iter()
                .map(|p| div().text_xs().text_color(colors.danger).child(p)),
        )
        .child(result_tabs::mode_bar(
            w,
            plant,
            sheet,
            settings::label,
            this,
            cx,
        ))
        .child(settings::settings(plant, can, advanced, first, this, cx));
    result_tabs::page(
        w,
        plant,
        sheet,
        this,
        result_tabs::Tabbed {
            id: "doc-costos",
            title: "Costos".into(),
            detail: "Costo de la corrida y de los lotes, desglose, escenarios y tarifas",
            actions: Vec::new(),
            results: body,
            configure: vec![config.into_any_element()],
            pending: false,
        },
        cx,
    )
}
