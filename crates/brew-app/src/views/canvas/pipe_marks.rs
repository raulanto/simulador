//! Marcas de las tuberías sobre el plano: la designación de cada línea (capa «Designaciones»,
//! con ⚠ si tiene problemas de diseño) y los quiebres de la tubería elegida, que se arrastran
//! para cambiar su recorrido.

use std::collections::BTreeSet;

use brew_core::piping::check;
use brew_core::{ElementId, Plant};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    div, px,
};

use super::pipes::{longest, route};
use crate::app::PlantWindow;
use crate::scale::xy;

/// Lado del cuadro de un quiebre, en px.
const KNOT: f32 = 10.0;

pub fn labels(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let flagged: BTreeSet<ElementId> = check::problems(p)
        .into_iter()
        .map(|x| x.connection_id)
        .collect();
    p.connections
        .iter()
        .filter(|c| !c.style.hidden && c.spec.is_some())
        .filter_map(|c| {
            let name = p.designation(c)?;
            let ((x, y), (dx, _)) = longest(&route(w, plant, c)?)?;
            let warn = flagged.contains(&c.id);
            let text = if warn { format!("⚠ {name}") } else { name };
            // En un tramo horizontal va encima; en uno vertical, a la derecha.
            let (left, top) = if dx.abs() > 0.5 {
                (x - 60.0, y - 22.0)
            } else {
                (x + 8.0, y - 8.0)
            };
            Some(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .px_1()
                    .rounded_sm()
                    .bg(colors.bg.opacity(0.85))
                    .text_xs()
                    .text_color(if warn {
                        colors.warning
                    } else {
                        colors.fg_muted
                    })
                    .child(text)
                    .into_any_element(),
            )
        })
        .collect()
}

pub fn waypoints(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let Some(c) = w
        .selected_pipe
        .as_ref()
        .and_then(|id| plant.project.connections.iter().find(|c| &c.id == id))
    else {
        return vec![];
    };
    let Some(points) = route(w, plant, c) else {
        return vec![];
    };
    let count = c.spec.as_ref().map_or(0, |s| s.waypoints.len());
    // Los quiebres son los puntos entre los dos extremos.
    points
        .iter()
        .skip(1)
        .take(count)
        .enumerate()
        .map(|(i, (x, y))| {
            let (id, this) = (c.id.clone(), this.clone());
            div()
                .id(("quiebre", i))
                .absolute()
                .left(px(x - KNOT / 2.0))
                .top(px(y - KNOT / 2.0))
                .size(px(KNOT))
                .border_1()
                .border_color(colors.accent)
                .bg(colors.surface)
                .cursor_move()
                .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                    cx.stop_propagation();
                    let at = xy(e.position);
                    this.update(cx, |w, cx| {
                        w.press_waypoint(id.clone(), i, at);
                        cx.notify();
                    })
                })
                .into_any_element()
        })
        .collect()
}
