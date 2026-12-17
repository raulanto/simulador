//! Panel izquierdo en pestañas: tablero, secuencias y catálogo.

use brew_core::Plant;
use ely_gpui_component::{forms::Choice, navigation::Tabs};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::{board, catalog, sequences};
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
    };
    let tabs = [
        Choice::new("tablero", "Tablero"),
        Choice::new("secuencias", "Secuencias"),
        Choice::new("catalogo", "Catálogo"),
    ];
    // Solo la tira de pestañas: el panel va aparte para que su alto quede limitado y se desplace.
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(
            Tabs::new("panel-izquierdo", tabs, selected).on_change(move |value, _, cx| {
                let side = match value.as_ref() {
                    "secuencias" => Side::Sequences,
                    "catalogo" => Side::Catalog,
                    _ => Side::Board,
                };
                this.update(cx, |w, cx| {
                    w.side = side;
                    cx.notify();
                })
            }),
        )
        .child(div().flex().flex_col().flex_1().min_h_0().child(panel))
}
