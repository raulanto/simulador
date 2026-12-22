//! Barra de actividad (iconos fijos a la izquierda) y el panel de la sección elegida:
//! proyectos, tablero, banco, catálogo, interbloqueos, capas, solicitudes, dibujo o ayuda.
//! Pulsar el icono activo cierra el panel. Experimentos, Estadísticas, Historial, Materiales,
//! Lotes y Usuarios se trabajan en su pestaña: su icono la abre sin tocar el panel.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    shell::{ActivityBar, ActivityItem},
    typography::Heading,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::{act, board, catalog, interlocks, layers, projects, requests};
use crate::app::store_form::Sheet;
use crate::app::{PlantWindow, Side};

/// Id de la sección (el que se guarda entre sesiones).
pub fn side_id(side: Side) -> &'static str {
    SECTIONS
        .iter()
        .find(|(s, ..)| *s == side)
        .map_or("tablero", |(_, id, ..)| id)
}

pub fn side_from_id(id: &str) -> Option<Side> {
    SECTIONS
        .iter()
        .find(|(_, i, ..)| *i == id)
        .map(|(s, ..)| *s)
}

const SECTIONS: [(Side, &str, IconName, &str); 20] = [
    (
        Side::Projects,
        "proyectos",
        IconName::FolderOpen,
        "Proyectos y plantillas",
    ),
    (Side::Board, "tablero", IconName::LayoutDashboard, "Tablero"),
    (Side::Bank, "banco", IconName::Shapes, "Banco de símbolos"),
    (Side::Catalog, "catalogo", IconName::Package, "Catálogo"),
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
        Side::Interlocks,
        "interbloqueos",
        IconName::Shield,
        "Interbloqueos",
    ),
    (Side::Layers, "capas", IconName::Layers, "Capas"),
    (Side::Materials, "materiales", IconName::Box, "Materiales"),
    (Side::Batches, "lotes", IconName::ClipboardCheck, "Lotes"),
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
        Side::Experiments => Some(Sheet::Experiments),
        _ => None,
    }
}

pub fn activity_bar(w: &PlantWindow, plant: &Plant, this: Entity<PlantWindow>) -> impl IntoElement {
    let bar = SECTIONS.iter().fold(
        ActivityBar::new("actividad"),
        |bar, (side, id, icon, label)| {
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
            let item = ActivityItem::new(*id, *icon, label);
            // Pendientes de autorizar y avisos de almacén, a la vista sin abrir el panel.
            let count = match side {
                Side::Requests => plant.requests().len(),
                Side::Materials => plant.project.inventory.warnings(plant.today()).len(),
                Side::Experiments => usize::from(w.experiments.job.is_some()),
                // Disparados, enclavados o puenteados: lo que pide atención.
                Side::Interlocks => plant
                    .project
                    .interlocks
                    .iter()
                    .filter(|il| {
                        !matches!(
                            plant.interlock_state(il),
                            brew_core::InterlockStatus::Ok | brew_core::InterlockStatus::Pending(_)
                        )
                    })
                    .count(),
                _ => 0,
            };
            bar.item(if count > 0 {
                item.badge(count as u32)
            } else {
                item
            })
        },
    );
    // Activo: la sección cuya pestaña está enfocada, si no la del panel abierto.
    let tab = SECTIONS
        .iter()
        .find(|s| page_of(s.0).is_some() && page_of(s.0) == w.form.sheet);
    let bar = match tab.or(SECTIONS.iter().find(|s| s.0 == w.side && w.show_side)) {
        Some(s) => bar.selected(s.1),
        None => bar,
    };
    bar.on_select(move |id, _, cx| {
        let picked = SECTIONS.iter().find(|s| s.1 == id.as_ref()).map(|s| s.0);
        this.update(cx, |w, cx| {
            match picked {
                // Se trabaja en su pestaña: se abre o enfoca y el panel queda como estaba.
                Some(Side::Experiments) => w.open_experiments(cx),
                Some(side) if page_of(side).is_some() => {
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
                Some(side) if w.show_side && w.side == side => w.show_side = false,
                Some(side) => {
                    w.side = side;
                    w.show_side = true;
                }
                None => {}
            }
            cx.notify();
        })
    })
}

pub fn side_panel(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let panel: AnyElement = match w.side {
        Side::Board => board(plant, this.clone(), cx).into_any_element(),
        Side::Catalog => catalog(w, plant, this.clone(), cx).into_any_element(),
        Side::Projects => projects(w, this.clone(), cx).into_any_element(),
        Side::Layers => layers(w, plant, this.clone(), cx).into_any_element(),
        Side::Requests => requests(w, plant, this.clone(), cx).into_any_element(),
        Side::Interlocks => interlocks(w, plant, this.clone(), cx).into_any_element(),
        Side::Help => crate::views::help::help(w, this.clone(), cx).into_any_element(),
        Side::Bank => super::bank::bank(w, this.clone(), cx).into_any_element(),
        // No llegan aquí (`page_of`): por si acaso, el tablero.
        Side::Experiments
        | Side::Statistics
        | Side::History
        | Side::Formulas
        | Side::Sheets
        | Side::Costs
        | Side::Maintenance
        | Side::Packaging
        | Side::Materials
        | Side::Batches
        | Side::Users => board(plant, this.clone(), cx).into_any_element(),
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
