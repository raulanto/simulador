//! Pestaña «Mantenimiento y turnos» (ADR 0012): OEE por equipo, Pareto de paros, órdenes y la
//! configuración de fallas, planes, calendarios y ciclos ideales.

mod calendars;
mod fields;
mod plans;
mod results;
mod settings;

use brew_core::{Permission, Plant};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::form;

pub fn maintenance_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let can = plant.can(&w.user, Permission::Maintenance);
    let problems = brew_core::manufacturing::problems(&plant.project, &plant.project.manufacturing);
    let mut config = form::section(
        "Configuración",
        "Los cambios se guardan al salir del campo y se deshacen con Ctrl+Z. Las fallas y los \
         turnos se sortean con la semilla del proyecto: la misma semilla da la misma corrida.",
        cx,
    );
    if !can {
        config = config.child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Solo quien tiene «Mantenimiento y turnos» puede cambiarla."),
        );
    }
    config = config
        .children(
            problems
                .into_iter()
                .map(|p| div().text_xs().text_color(colors.danger).child(p)),
        )
        .child(settings::settings(plant, can, this, cx));
    let mut body = vec![
        results::tiles(plant, cx),
        form::section(
            "OEE por equipo",
            "OEE = disponibilidad × rendimiento × calidad. Disponibilidad: tiempo planeado (sin \
             fuera de turno ni preventivo) menos fallas, cambios y falta de operador. \
             Rendimiento: piezas × ciclo ideal sobre el tiempo disponible, o el tiempo encendido \
             si no hay ciclo ideal. Calidad: buenas sobre hechas.",
            cx,
        )
        .child(results::oee_table(plant, cx))
        .into_any_element(),
        form::section(
            "Paros por causa",
            "Horas de paro por causa, de mayor a menor (Pareto), con cuántos paros y el % \
             acumulado. Falla, mantenimiento, cambio de formato, falta de material, bloqueado \
             aguas abajo y sin operador.",
            cx,
        )
        .child(results::pareto_chart(plant, cx))
        .into_any_element(),
        form::section(
            "Órdenes y reparaciones",
            "Reparaciones en curso o esperando técnico, y los últimos preventivos.",
            cx,
        )
        .child(results::orders(plant, cx))
        .into_any_element(),
        config.into_any_element(),
    ];
    if let Some(n) =
        crate::views::guide::notice(w, plant, crate::app::store_form::Sheet::Maintenance, this)
    {
        body.insert(0, n);
    }
    form::page(
        "doc-mantenimiento",
        "Mantenimiento y turnos".into(),
        "Fallas, mantenimiento, turnos, OEE y tiempos muertos",
        Vec::new(),
        body,
        cx,
    )
}
