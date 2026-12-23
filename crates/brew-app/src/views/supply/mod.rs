//! Pestaña «Inventario y compras» (ADR 0014): nivel de servicio, quiebres y costo del
//! inventario, cada material con su nivel, punto de reorden y cobertura, el diente de sierra,
//! las órdenes de compra y la configuración de políticas, proveedores y demanda.

mod dist;
mod policies;
mod settings;
mod table;

use brew_core::{Permission, Plant};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::statistics::tile;
use crate::views::{form, format, result_tabs};

pub fn supply_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let s = &plant.project.supply;
    let can_order = plant.can(&w.user, Permission::ManageBatches);
    let can_edit = plant.can(&w.user, Permission::EditRules);
    let body = vec![
        tiles(plant, cx),
        form::section(
            "Materiales",
            "Disponible es lo aprobado y sin apartar; la posición suma lo que viene en camino y \
             resta lo pendiente con clientes. Se pide al bajar la posición del punto de reorden \
             (s = demanda × entrega + stock de seguridad) o en cada revisión periódica.",
            cx,
        )
        .child(table::materials(plant, can_order, this, cx))
        .into_any_element(),
        form::section(
            "Nivel en el tiempo",
            "El diente de sierra de cada material con política, con su punto de reorden.",
            cx,
        )
        .child(table::saw_tooth(plant, cx))
        .into_any_element(),
        form::section(
            "Órdenes de compra",
            "Las que coloca la planta sola o a mano. Al llegar entran como un lote por la \
             recepción de siempre (con inspección si la pide la clase y caducidad por la vida de \
             anaquel).",
            cx,
        )
        .child(table::orders(plant, cx))
        .into_any_element(),
    ];
    let mut config = form::section(
        "Configuración",
        "Políticas por material, términos de cada proveedor y pedidos de clientes. Los valores \
         de la plantilla son de ejemplo.",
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
            brew_core::supply::problems(&plant.project, s)
                .into_iter()
                .map(|p| div().text_xs().text_color(colors.danger).child(p)),
        )
        .child(result_tabs::mode_bar(
            w,
            plant,
            crate::app::store_form::Sheet::Supply,
            settings::label,
            this,
            cx,
        ))
        .child(settings::settings(
            plant,
            can_edit,
            w.config_ui
                .is_advanced(crate::app::store_form::Sheet::Supply),
            crate::app::config_mode::missing_supply(&crate::app::guide::Facts::of(w, plant)),
            this,
            cx,
        ));
    result_tabs::page(
        w,
        plant,
        crate::app::store_form::Sheet::Supply,
        this,
        result_tabs::Tabbed {
            id: "doc-compras",
            title: "Inventario y compras".into(),
            detail: "Políticas de reposición, órdenes de compra y servicio · consola: inventario [MATERIAL] \
         | compras [pedir MATERIAL]",
            actions: Vec::new(),
            results: body,
            configure: vec![config.into_any_element()],
            pending: false,
        },
        cx,
    )
}

fn tiles(plant: &Plant, cx: &App) -> AnyElement {
    let p = &plant.project;
    let run = plant.supply();
    let (mut demanded, mut filled, mut stockouts, mut backlog) = (0.0, 0.0, 0, 0.0);
    let (mut cycles, mut ok) = (0, 0);
    for m in run.materials.values() {
        demanded += m.demanded;
        filled += m.filled;
        stockouts += m.stockouts;
        backlog += m.backlog;
        cycles += m.cycles;
        ok += m.cycles_ok;
    }
    let hours = plant.stats().time_s / 3600.0;
    let value: f64 = p
        .inventory
        .materials
        .iter()
        .map(|m| p.inventory.available_of(&m.id) * brew_core::stats::unit_price(p, &m.id))
        .sum();
    let cost = brew_core::cost::run_cost(plant);
    let inv_cost = cost.of(brew_core::cost::Concept::Inventory);
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(tile(
            "inv-t-fill",
            "Fill rate",
            if demanded > 0.0 {
                format::percent(100.0 * filled / demanded)
            } else {
                "—".into()
            },
            format!(
                "{} de {} pedidos por clientes",
                format::number(filled),
                format::number(demanded)
            ),
            "Lo que se sirvió al momento entre lo que pidieron los clientes.",
            cx,
        ))
        .child(tile(
            "inv-t-ciclo",
            "Servicio de ciclo",
            if cycles > 0 {
                format::percent(100.0 * f64::from(ok) / f64::from(cycles))
            } else {
                "—".into()
            },
            format!("{ok} de {cycles} reposiciones sin quiebre"),
            "Ciclos de reposición (de una llegada a la siguiente) en que no se acabó el material.",
            cx,
        ))
        .child(tile(
            "inv-t-quiebres",
            "Quiebres de stock",
            stockouts.to_string(),
            format!("pendiente con clientes {}", format::number(backlog)),
            "Veces que un material con política o demanda llegó a cero disponible.",
            cx,
        ))
        .child(tile(
            "inv-t-abiertas",
            "Órdenes en camino",
            run.open().count().to_string(),
            format!("{} en la corrida", run.orders.len()),
            "Órdenes de compra que todavía no llegan.",
            cx,
        ))
        .child(tile(
            "inv-t-valor",
            "Inventario",
            cost.currency.format(value),
            format!(
                "pedir y mantener {} en {} h",
                cost.currency.format(inv_cost),
                format::number(hours)
            ),
            "Valor de lo disponible al precio de sus lotes (o el costo estándar); abajo, el costo \
             de pedir y de mantener inventario de la corrida medida.",
            cx,
        ))
        .into_any_element()
}
