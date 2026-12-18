//! Barra de actividad (iconos fijos a la izquierda) y el panel de la sección elegida:
//! tablero, secuencias, catálogo o capas. Pulsar el icono activo cierra el panel.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    shell::{ActivityBar, ActivityItem},
    typography::Heading,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::{act, board, catalog, layers, sequences};
use crate::app::{PlantWindow, Side};

const SECTIONS: [(Side, &str, IconName, &str); 4] = [
    (Side::Board, "tablero", IconName::LayoutDashboard, "Tablero"),
    (
        Side::Sequences,
        "secuencias",
        IconName::ListOrdered,
        "Secuencias",
    ),
    (Side::Catalog, "catalogo", IconName::Package, "Catálogo"),
    (Side::Layers, "capas", IconName::Layers, "Capas"),
];

pub fn activity_bar(w: &PlantWindow, plant: &Plant, this: Entity<PlantWindow>) -> impl IntoElement {
    let open = plant.alerts().open().count() as u32;
    let bar = SECTIONS.iter().fold(
        ActivityBar::new("actividad"),
        |bar, (_, id, icon, label)| bar.item(ActivityItem::new(*id, *icon, *label)),
    );
    let bar =
        bar.footer(ActivityItem::new("alertas", IconName::Bell, "Alertas y bitácora").badge(open));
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
                }
                None => w.show_bottom = !w.show_bottom,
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
        Side::Sequences => sequences(w, plant, this.clone(), cx).into_any_element(),
        Side::Catalog => catalog(this.clone()).into_any_element(),
        Side::Layers => layers(w, plant, this.clone(), cx).into_any_element(),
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
