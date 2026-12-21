//! Marcas de las tuberías sobre el plano: la designación de cada línea (capa «Designaciones»,
//! con ⚠ si tiene problemas de diseño) y los quiebres de la tubería elegida, que se arrastran
//! para cambiar su recorrido.

use std::collections::BTreeSet;

use brew_core::piping::check;
use brew_core::{ElementId, Plant};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    div, prelude::FluentBuilder, px,
};

use super::pipes::{longest, route};
use crate::app::PlantWindow;
use crate::scale::xy;

/// Lado del cuadro de un quiebre, en px.
const KNOT: f32 = 10.0;

/// Desde este zoom la designación va completa; más lejos, abreviada (servicio y número).
const FULL_ZOOM: f32 = 0.35;

/// `DN25-MOS-003-SS316L-N` → `MOS-003`.
fn short(full: &str) -> String {
    let parts: Vec<&str> = full.split('-').collect();
    match parts.as_slice() {
        [_, service, number, ..] => format!("{service}-{number}"),
        _ => full.to_string(),
    }
}

pub fn labels(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let flagged: BTreeSet<ElementId> = check::problems(p)
        .into_iter()
        .map(|x| x.connection_id)
        .collect();
    let mut placed: Vec<(f32, f32, f32, f32)> = Vec::new();
    p.connections
        .iter()
        .filter(|c| !c.style.hidden && c.spec.is_some())
        .filter_map(|c| {
            let full = p.designation(c)?;
            let ((x, y), (dx, _)) = longest(&route(w, plant, c)?)?;
            let warn = flagged.contains(&c.id);
            let picked = w.selected_pipe.as_ref() == Some(&c.id);
            let text = if picked || w.viewport.zoom >= FULL_ZOOM {
                full
            } else {
                short(&full)
            };
            let (wd, ht) = (
                text.chars().count() as f32 * 6.2 + if warn { 14.0 } else { 6.0 },
                16.0,
            );
            // En un tramo horizontal va encima; en uno vertical, a la derecha.
            let (left, mut top) = if dx.abs() > 0.5 {
                (x - wd / 2.0, y - 22.0)
            } else {
                (x + 8.0, y - 8.0)
            };
            // Si choca con otra designación baja un renglón; tras tres intentos se omite.
            let hits = |t: f32, placed: &[(f32, f32, f32, f32)]| {
                placed.iter().any(|&(l, tp, w2, h2)| {
                    left < l + w2 && l < left + wd && t < tp + h2 && tp < t + ht
                })
            };
            let mut tries = 0;
            while hits(top, &placed) && !picked {
                if tries == 3 {
                    return None;
                }
                top += ht + 2.0;
                tries += 1;
            }
            placed.push((left, top, wd, ht));
            Some(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_1()
                    .rounded_sm()
                    .bg(colors.bg.opacity(0.85))
                    .text_xs()
                    .whitespace_nowrap()
                    .text_color(colors.fg_muted)
                    // Problema de diseño: una marca chica; el detalle está en «Problemas de diseño».
                    .when(warn, |d| {
                        d.child(div().size(px(6.0)).rounded_full().bg(colors.warning))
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

#[cfg(test)]
mod tests {
    #[test]
    fn short_designation_keeps_service_and_number() {
        assert_eq!(super::short("DN25-MOS-003-SS316L-N"), "MOS-003");
        assert_eq!(super::short("libre"), "libre");
    }
}
