//! Barra de actividad (iconos fijos a la izquierda) y el panel de la sección elegida:
//! proyectos, banco, catálogo, capas, solicitudes, dibujo o ayuda (tablero e interbloqueos
//! pasaron al panel derecho).
//! Pulsar el icono activo cierra el panel. Experimentos, Estadísticas, Historial, Materiales,
//! Lotes y Usuarios se trabajan en su pestaña: su icono la abre sin tocar el panel. Las de
//! análisis y planta tienen su icono en la barra derecha (`RIGHT_TABS`).

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    typography::Heading,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::rail::{Entry, rail};
use super::{act, catalog, layers, projects, requests};
use crate::app::store_form::Sheet;
use crate::app::{PlantWindow, Side};

/// Si la sección se muestra: su módulo está encendido o no es de ningún módulo (ADR 0016).
pub fn shown(plant: &Plant, id: &str) -> bool {
    brew_core::modules::owner_of_section(id).is_none_or(|m| plant.project.module_on(m))
}

/// Id de la sección (el que se guarda entre sesiones).
pub fn side_id(side: Side) -> &'static str {
    SECTIONS
        .iter()
        .find(|(s, ..)| *s == side)
        .map_or("capas", |(_, id, ..)| id)
}

pub fn side_from_id(id: &str) -> Option<Side> {
    SECTIONS
        .iter()
        .find(|(_, i, ..)| *i == id)
        .map(|(s, ..)| *s)
}

/// Todas las secciones con id guardado, icono y nombre; cada una sale en una sola barra
/// (`LEFT` aquí, `RIGHT_TABS` en la derecha). Ningún icono se repite entre las dos.
const SECTIONS: [(Side, &str, IconName, &str); 20] = [
    (
        Side::Projects,
        "proyectos",
        IconName::FolderOpen,
        "Proyectos y plantillas",
    ),
    (Side::Bank, "banco", IconName::Shapes, "Banco de símbolos"),
    (Side::Catalog, "catalogo", IconName::Library, "Catálogo"),
    (
        Side::Experiments,
        "experimentos",
        IconName::Dices,
        "Experimentos",
    ),
    (
        Side::Statistics,
        "estadisticas",
        IconName::ChartColumn,
        "Estadísticas",
    ),
    (Side::History, "historial", IconName::History, "Historial"),
    (
        Side::Formulas,
        "formulas",
        IconName::SquareFunction,
        "Fórmulas",
    ),
    (
        Side::Sheets,
        "hojas",
        IconName::FileSpreadsheet,
        "Hojas de cálculo",
    ),
    (Side::Costs, "costos", IconName::DollarSign, "Costos"),
    (
        Side::Maintenance,
        "mantenimiento",
        IconName::Wrench,
        "Mantenimiento y turnos",
    ),
    (
        Side::Packaging,
        "envasado",
        IconName::Package,
        "Línea de envasado",
    ),
    (
        Side::Supply,
        "compras",
        IconName::Kanban,
        "Inventario y compras",
    ),
    (
        Side::Transport,
        "transporte",
        IconName::Map,
        "Logística y transporte",
    ),
    (Side::Layers, "capas", IconName::Layers, "Capas"),
    (
        Side::Materials,
        "materiales",
        IconName::Archive,
        "Materiales",
    ),
    (Side::Batches, "lotes", IconName::Tag, "Lotes"),
    (Side::Users, "usuarios", IconName::Users, "Usuarios y roles"),
    (
        Side::Requests,
        "solicitudes",
        IconName::Inbox,
        "Solicitudes",
    ),
    (Side::Drawing, "dibujo", IconName::Pencil, "Dibujo P&ID"),
    (Side::Help, "ayuda", IconName::Info, "Ayuda"),
];

/// Izquierda: construir el proyecto. Proyecto; plano; almacén; personas. Ayuda va abajo.
const LEFT: [&[Side]; 4] = [
    &[Side::Projects],
    &[Side::Layers, Side::Drawing, Side::Bank, Side::Catalog],
    &[Side::Materials, Side::Batches],
    &[Side::Users, Side::Requests],
];

/// Derecha, debajo de sus paneles: analizar (pestañas) y planta (pestañas).
pub const RIGHT_TABS: [&[Side]; 2] = [
    &[
        Side::Experiments,
        Side::Statistics,
        Side::History,
        Side::Formulas,
        Side::Sheets,
    ],
    &[
        Side::Costs,
        Side::Maintenance,
        Side::Packaging,
        Side::Supply,
        Side::Transport,
    ],
];

/// La pestaña de una sección que se trabaja ahí (Experimentos se abre con `open_experiments`).
pub fn page_of(side: Side) -> Option<Sheet> {
    match side {
        Side::Materials => Some(Sheet::MaterialsPage),
        Side::Batches => Some(Sheet::LotsPage),
        Side::Users => Some(Sheet::UsersPage),
        Side::Statistics => Some(Sheet::Statistics),
        Side::History => Some(Sheet::History),
        Side::Formulas => Some(Sheet::Formulas),
        Side::Sheets => Some(Sheet::Sheets),
        Side::Costs => Some(Sheet::Costs),
        Side::Maintenance => Some(Sheet::Maintenance),
        Side::Packaging => Some(Sheet::Packaging),
        Side::Supply => Some(Sheet::Supply),
        Side::Transport => Some(Sheet::Transport),
        Side::Experiments => Some(Sheet::Experiments),
        _ => None,
    }
}

/// El módulo de una pestaña de documento (ADR 0016), por su sección o a mano.
pub fn module_of_sheet(sheet: Sheet) -> Option<brew_core::modules::ModuleId> {
    use brew_core::modules::{ModuleId, owner_of_section};
    match sheet {
        Sheet::LoadList => Some(ModuleId::Electrical),
        sheet => SECTIONS
            .iter()
            .find(|s| page_of(s.0) == Some(sheet))
            .and_then(|s| owner_of_section(s.1)),
    }
}

/// El icono de una sección, con su tooltip y su insignia.
pub fn entry(w: &PlantWindow, plant: &Plant, side: Side) -> Entry {
    let (_, id, icon, label) =
        SECTIONS
            .iter()
            .find(|s| s.0 == side)
            .copied()
            .unwrap_or((side, "", IconName::Info, ""));
    // La corrida de un experimento se ve en el tooltip del dado sin abrir la pestaña.
    let label = match (side, w.experiments.job.as_ref()) {
        (Side::Experiments, Some(j)) => format!(
            "{label} · corriendo «{}»: {} de {}{}",
            j.experiment.name,
            j.done(),
            j.experiment.replications,
            j.remaining_s().map_or(String::new(), |s| format!(
                ", faltan ~{}",
                super::format::duration(s)
            ))
        ),
        _ => label.to_string(),
    };
    // Pendientes de autorizar y avisos de almacén, a la vista sin abrir el panel.
    let badge = match side {
        Side::Requests => plant.requests().len(),
        Side::Materials => plant.project.inventory.warnings(plant.today()).len(),
        Side::Experiments => usize::from(w.experiments.job.is_some()),
        _ => 0,
    };
    Entry {
        id,
        icon,
        label,
        badge,
    }
}

/// La sección cuya pestaña está enfocada.
pub fn focused_tab(w: &PlantWindow) -> Option<&'static str> {
    SECTIONS
        .iter()
        .find(|s| page_of(s.0).is_some() && page_of(s.0) == w.form.sheet)
        .map(|s| s.1)
}

/// Lo que hace pulsar una sección, en cualquiera de las dos barras.
pub fn open_section(w: &mut PlantWindow, side: Side, cx: &mut gpui::Context<PlantWindow>) {
    match side {
        // Se trabaja en su pestaña: se abre o enfoca y el panel queda como estaba.
        Side::Experiments => w.open_experiments(cx),
        side if page_of(side).is_some() => {
            if side == Side::History {
                w.history_reload();
            }
            // La primera hoja queda elegida al abrir.
            if side == Side::Sheets
                && w.formulas.sheet.is_none()
                && let Some(id) = w
                    .plant
                    .as_ref()
                    .ok()
                    .and_then(|p| p.project.formulas.sheets.first())
                    .map(|s| s.id.clone())
            {
                w.sheet_pick(id, cx);
            }
            if let Some(page) = page_of(side) {
                w.open_page(page);
            }
        }
        // El icono activo cierra su panel; otro lo cambia.
        side if w.show_side && w.side == side => w.show_side = false,
        side => {
            w.side = side;
            w.show_side = true;
        }
    }
}

pub fn activity_bar(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let groups = LEFT
        .iter()
        .map(|g| {
            g.iter()
                .filter(|s| shown(plant, side_id(**s)))
                .map(|s| entry(w, plant, *s))
                .collect::<Vec<_>>()
        })
        .filter(|g| !g.is_empty())
        .collect();
    // Activo: la sección cuya pestaña está enfocada, si no la del panel abierto.
    let open = w.show_side.then(|| side_id(w.side));
    let selected: Vec<&str> = focused_tab(w).or(open).into_iter().collect();
    rail(
        "actividad",
        groups,
        vec![entry(w, plant, Side::Help)],
        &selected,
        false,
        move |id, cx| {
            let Some(side) = side_from_id(id) else {
                return;
            };
            this.update(cx, |w, cx| {
                open_section(w, side, cx);
                cx.notify();
            })
        },
        cx,
    )
}

/// Un panel que no se desplaza solo, en un área con barra que ocupa el alto que queda.
fn scroll(id: &'static str, body: impl IntoElement) -> AnyElement {
    ely_gpui_component::layout::ScrollArea::new(id)
        .vertical()
        .size_full()
        .child(body)
        .into_any_element()
}

pub fn side_panel(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let panel: AnyElement = match w.side {
        Side::Catalog => catalog(w, plant, this.clone(), cx).into_any_element(),
        // Sin desplazamiento propio: se desplazan aquí (los demás traen el suyo).
        Side::Projects => scroll(
            "panel-proyectos",
            gpui::div()
                .flex()
                .flex_col()
                .gap_3()
                .child(super::guide::first_steps(w, plant, &this, cx))
                .child(projects(w, this.clone(), cx)),
        ),
        Side::Layers => layers(w, plant, this.clone(), cx).into_any_element(),
        Side::Requests => scroll("panel-solicitudes", requests(w, plant, this.clone(), cx)),
        Side::Help => scroll("panel-ayuda", crate::views::help::help(w, this.clone(), cx)),
        Side::Bank => super::bank::bank(w, this.clone(), cx).into_any_element(),
        // No llegan aquí (`page_of`): por si acaso, las capas.
        Side::Experiments
        | Side::Statistics
        | Side::History
        | Side::Formulas
        | Side::Sheets
        | Side::Costs
        | Side::Maintenance
        | Side::Packaging
        | Side::Supply
        | Side::Transport
        | Side::Materials
        | Side::Batches
        | Side::Users => layers(w, plant, this.clone(), cx).into_any_element(),
        Side::Drawing => {
            crate::views::pid::drawing_panel(w, plant, this.clone(), cx).into_any_element()
        }
    };
    let title = SECTIONS.iter().find(|s| s.0 == w.side).map_or("", |s| s.3);
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(div().flex_1().child(Heading::h4(title)))
                .child(
                    IconButton::new("cerrar-izq", IconName::X)
                        .variant(ButtonVariant::Ghost)
                        .tooltip("Ocultar este panel")
                        .on_click(act(&this, |w| w.show_side = false)),
                ),
        )
        .child(div().flex().flex_col().flex_1().min_h_0().child(panel))
}

#[cfg(test)]
#[path = "side_panel_tests.rs"]
mod tests;
