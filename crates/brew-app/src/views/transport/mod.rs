//! Pestaña «Logística y transporte» (ADR 0015): la flota en la corrida (utilización, viajes,
//! distancia, espera por vehículo y por carril), los viajes pendientes y entregados, y la
//! configuración de la red, los vehículos, las bandas y qué movimientos viajan.

mod network;

pub use network::fresh;
mod fleet;
mod settings;
mod tables;

use brew_core::{Permission, Plant};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::statistics::tile;
use crate::views::{form, format, result_tabs};

pub fn transport_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let can_edit = plant.can(&w.user, Permission::EditRules);
    let body = vec![
        tiles(plant, cx),
        form::section(
            "Flota",
            "Cada vehículo con su estado, viajes (en vacío: cuando tuvo que ir por la carga), \
             distancia y utilización (cargando, andando o descargando entre el tiempo medido). \
             La espera por carril es el tiempo detenido en un nodo porque otro ocupaba un \
             segmento de un solo carril.",
            cx,
        )
        .child(tables::vehicles(plant, cx))
        .into_any_element(),
        form::section(
            "Viajes",
            "Los pedidos que esperan vehículo o van en camino, y los últimos entregados. Con una \
             regla de movimiento, las órdenes de compra y el producto terminado viajan; sin red \
             todo sigue instantáneo, como antes.",
            cx,
        )
        .child(tables::jobs(plant, cx))
        .into_any_element(),
    ];
    let t = &plant.project.transport;
    let mut config = form::section(
        "Configuración",
        "Nodos y segmentos de la red (también se dibujan con la herramienta «Rutas» del plano), \
         vehículos, bandas y movimientos. Los valores de la plantilla son de ejemplo.",
        cx,
    );
    if !can_edit {
        config = config.child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Solo quien puede «Editar reglas» la cambia."),
        );
    }
    config = config
        .children(
            brew_core::transport::problems(&plant.project, t)
                .into_iter()
                .map(|p| div().text_xs().text_color(colors.danger).child(p)),
        )
        .child(result_tabs::mode_bar(
            w,
            plant,
            crate::app::store_form::Sheet::Transport,
            settings::label,
            this,
            cx,
        ))
        .child(settings::settings(
            plant,
            can_edit,
            w.config_ui
                .is_advanced(crate::app::store_form::Sheet::Transport),
            crate::app::config_mode::missing_transport(&crate::app::guide::Facts::of(w, plant)),
            this,
            cx,
        ));
    result_tabs::page(
        w,
        plant,
        crate::app::store_form::Sheet::Transport,
        this,
        result_tabs::Tabbed {
            id: "doc-transporte",
            title: "Logística y transporte".into(),
            detail: "Montacargas, AGV y bandas sobre una red de rutas · consola: flota | rutas [A B | viaje \
         A B]",
            actions: Vec::new(),
            results: body,
            configure: vec![config.into_any_element()],
            pending: false,
        },
        cx,
    )
}

fn tiles(plant: &Plant, cx: &App) -> AnyElement {
    let r = brew_core::stats::report(plant, None);
    let v = |k: &str| r.value(&format!("trn/flota/{k}")).unwrap_or(0.0);
    let cost = brew_core::cost::run_cost(plant);
    let money = cost.of(brew_core::cost::Concept::Transport);
    let run = plant.transport();
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(tile(
            "trn-t-util",
            "Utilización de la flota",
            format::percent(v("utilizacion")),
            format!("{} vehículos", plant.project.transport.vehicles.len()),
            "Promedio de la utilización de los vehículos en el tiempo medido.",
            cx,
        ))
        .child(tile(
            "trn-t-viajes",
            "Viajes",
            format::number(v("viajes")),
            format!("{} km recorridos", format::number(v("distancia_km"))),
            "Viajes terminados por los vehículos y la distancia que anduvieron, con y sin carga.",
            cx,
        ))
        .child(tile(
            "trn-t-espera",
            "Espera por vehículo",
            format::duration(v("espera")),
            format!("{} pendientes", run.waiting().count()),
            "De que se pide un viaje a que un vehículo recoge la carga, en promedio.",
            cx,
        ))
        .child(tile(
            "trn-t-carril",
            "Congestión",
            format::duration(v("congestion")),
            "detenidos por un carril ocupado".into(),
            "Tiempo total que los vehículos esperaron en un nodo a que se liberara un segmento \
             de un solo carril.",
            cx,
        ))
        .child(tile(
            "trn-t-costo",
            "Costo del transporte",
            cost.currency.format(money),
            "por hora en servicio y por km".into(),
            "Concepto «Transporte» del costo de la corrida.",
            cx,
        ))
        .into_any_element()
}
