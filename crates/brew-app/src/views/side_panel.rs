//! Panel izquierdo en pestañas: tablero, secuencias, catálogo y capas.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    forms::Choice,
    navigation::Tabs,
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::{act, board, catalog, layers, sequences};
use crate::app::{PlantWindow, Side};

pub fn side_panel(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let (selected, panel): (&str, AnyElement) = match w.side {
        Side::Board => ("tablero", board(plant, this.clone(), cx).into_any_element()),
        Side::Sequences => (
            "secuencias",
            sequences(w, plant, this.clone(), cx).into_any_element(),
        ),
        Side::Catalog => ("catalogo", catalog(this.clone()).into_any_element()),
        Side::Layers => (
            "capas",
            layers(w, plant, this.clone(), cx).into_any_element(),
        ),
    };
    let tabs = [
        Choice::new("tablero", "Tablero"),
        Choice::new("secuencias", "Secuencias"),
        Choice::new("catalogo", "Catálogo"),
        Choice::new("capas", "Capas"),
    ];
    let close = this.clone();
    // Solo la tira de pestañas: el panel va aparte para que su alto quede limitado y se desplace.
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(
            div()
                .flex()
                .items_start()
                .gap_1()
                .child(div().flex_1().min_w_0().child(
                    Tabs::new("panel-izquierdo", tabs, selected).on_change(move |value, _, cx| {
                        let side = match value.as_ref() {
                            "secuencias" => Side::Sequences,
                            "catalogo" => Side::Catalog,
                            "capas" => Side::Layers,
                            _ => Side::Board,
                        };
                        this.update(cx, |w, cx| {
                            w.side = side;
                            cx.notify();
                        })
                    }),
                ))
                .child(
                    IconButton::new("cerrar-izq", IconName::X)
                        .variant(ButtonVariant::Ghost)
                        .tooltip("Ocultar este panel")
                        .on_click(act(&close, |w| w.show_side = false)),
                ),
        )
        .child(div().flex().flex_col().flex_1().min_h_0().child(panel))
}
