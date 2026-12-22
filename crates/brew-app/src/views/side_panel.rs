//! Barra de actividad (iconos fijos a la izquierda) y el panel de la sección elegida:
//! tablero, catálogo, capas, materiales, lotes, usuarios o solicitudes. Pulsar el
//! icono activo cierra el panel.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    shell::{ActivityBar, ActivityItem},
    typography::Heading,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::{
    act, batches, board, catalog, interlocks, layers, materials, projects, requests, users,
};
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

const SECTIONS: [(Side, &str, IconName, &str); 15] = [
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

pub fn activity_bar(w: &PlantWindow, plant: &Plant, this: Entity<PlantWindow>) -> impl IntoElement {
    let bar = SECTIONS.iter().fold(
        ActivityBar::new("actividad"),
        |bar, (side, id, icon, label)| {
            let item = ActivityItem::new(*id, *icon, *label);
            // Pendientes de autorizar y avisos de almacén, a la vista sin abrir el panel.
            let count = match side {
                Side::Requests => plant.requests().len(),
                Side::Materials => plant.project.inventory.warnings(plant.today()).len(),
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
    let bar = match SECTIONS.iter().find(|s| s.0 == w.side) {
        Some(s) if w.show_side => bar.selected(s.1),
        _ => bar,
    };
    bar.on_select(move |id, _, cx| {
        let picked = SECTIONS.iter().find(|s| s.1 == id.as_ref()).map(|s| s.0);
        this.update(cx, |w, cx| {
            match picked {
                // El icono activo cierra su panel; otro lo cambia.
                Some(side) if w.show_side && w.side == side => w.show_side = false,
                Some(side) => {
                    w.side = side;
                    w.show_side = true;
                    // Estas secciones se trabajan en su pestaña; el panel queda de resumen.
                    let page = match side {
                        Side::Materials => Some(Sheet::MaterialsPage),
                        Side::Batches => Some(Sheet::LotsPage),
                        Side::Users => Some(Sheet::UsersPage),
                        Side::Statistics => Some(Sheet::Statistics),
                        Side::History => {
                            w.history_reload();
                            Some(Sheet::History)
                        }
                        _ => None,
                    };
                    if let Some(page) = page {
                        w.open_page(page);
                    }
                    if side == Side::Experiments {
                        w.open_experiments(cx);
                    }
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
        Side::Materials => materials(w, plant, this.clone(), cx).into_any_element(),
        Side::Batches => batches(w, plant, this.clone(), cx).into_any_element(),
        Side::Users => users(w, plant, this.clone(), cx).into_any_element(),
        Side::Requests => requests(w, plant, this.clone(), cx).into_any_element(),
        Side::Interlocks => interlocks(w, plant, this.clone(), cx).into_any_element(),
        Side::Help => crate::views::help::help(w, this.clone(), cx).into_any_element(),
        Side::Bank => super::bank::bank(w, this.clone(), cx).into_any_element(),
        Side::Experiments => {
            super::experiments::experiments_side(w, plant, this.clone(), cx).into_any_element()
        }
        Side::Statistics => {
            super::statistics::statistics_side(plant, this.clone(), cx).into_any_element()
        }
        Side::History => super::history::history_side(w, this.clone(), cx).into_any_element(),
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
