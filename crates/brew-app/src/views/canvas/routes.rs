//! Capa «Rutas» (ADR 0015): segmentos de la red (punteados si son de un carril), bandas,
//! nodos con su nombre y los vehículos donde van en la corrida.

use brew_core::transport::{Transport, VehicleRun, VehicleState};
use brew_core::{ElementId, Plant, PositionMm};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};

use super::stroke::Stroke;
use crate::app::PlantWindow;
use crate::scale;

/// Medio lado del cuadro de un nodo y de un vehículo, en px.
const NODE: f32 = 4.0;
const CAR: f32 = 6.0;

fn to_px(w: &PlantWindow, p: PositionMm) -> (f32, f32) {
    w.viewport.to_view(scale::to_canvas(p))
}

fn node_px(w: &PlantWindow, t: &Transport, id: &ElementId) -> Option<(f32, f32)> {
    let n = t.node(id)?;
    Some(to_px(
        w,
        PositionMm {
            x: n.x_mm,
            y: n.y_mm,
        },
    ))
}

/// Dónde va el vehículo: en su segmento, a la fracción andada; si no, en su último nodo.
fn car_px(w: &PlantWindow, t: &Transport, r: &VehicleRun) -> Option<(f32, f32)> {
    let moving = matches!(
        r.state,
        VehicleState::ToPickup | VehicleState::Delivering | VehicleState::ToCharger
    );
    if moving
        && let (Some(&s), Some(a), Some(b)) = (
            r.route.segments.get(r.leg),
            r.route.nodes.get(r.leg),
            r.route.nodes.get(r.leg + 1),
        )
        && let (Some(pa), Some(pb), Some(seg)) =
            (node_px(w, t, a), node_px(w, t, b), t.segments.get(s))
    {
        let f = (r.progress_m / t.length_m(seg).max(1e-9)).clamp(0.0, 1.0) as f32;
        return Some((pa.0 + (pb.0 - pa.0) * f, pa.1 + (pb.1 - pa.1) * f));
    }
    node_px(w, t, &r.at)
}

pub fn shown(w: &PlantWindow, plant: &Plant) -> bool {
    w.pid.show_routes && !plant.project.transport.nodes.is_empty()
}

pub fn strokes(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<Stroke> {
    if !shown(w, plant) {
        return Vec::new();
    }
    let colors = &cx.theme().colors;
    let t = &plant.project.transport;
    let mut out = Vec::new();
    for s in &t.segments {
        if let (Some(a), Some(b)) = (node_px(w, t, &s.from), node_px(w, t, &s.to)) {
            let line = Stroke::line(vec![a, b], 2.0, colors.fg_muted);
            out.push(if s.single_lane { line.dashed() } else { line });
        }
    }
    for c in &t.conveyors {
        if let (Some(a), Some(b)) = (node_px(w, t, &c.from), node_px(w, t, &c.to)) {
            out.push(Stroke::line(vec![a, b], 5.0, colors.fg_muted.opacity(0.5)));
        }
    }
    for n in &t.nodes {
        let (x, y) = to_px(
            w,
            PositionMm {
                x: n.x_mm,
                y: n.y_mm,
            },
        );
        let picked = w.pid.route_from.as_ref() == Some(&n.id);
        let color = if picked {
            colors.accent
        } else {
            colors.fg_muted
        };
        out.push(
            Stroke::rect((x - NODE, y - NODE), (x + NODE, y + NODE), 1.5, color)
                .closed(Some(color)),
        );
    }
    for r in &plant.transport().vehicles {
        if let Some((x, y)) = car_px(w, t, r) {
            // Rojo solo si su equipo está en falla, mantenimiento o fuera de turno.
            let color = if r.down { colors.danger } else { colors.accent };
            out.push(
                Stroke::rect((x - CAR, y - CAR), (x + CAR, y + CAR), 1.5, color)
                    .closed(Some(color.opacity(0.6))),
            );
        }
    }
    out
}

pub fn labels(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<AnyElement> {
    if !shown(w, plant) {
        return Vec::new();
    }
    let colors = &cx.theme().colors;
    let t = &plant.project.transport;
    let label = |(x, y): (f32, f32), text: String, color| {
        div()
            .absolute()
            .left(px(x + 7.0))
            .top(px(y - 7.0))
            .text_xs()
            .whitespace_nowrap()
            .text_color(color)
            .child(text)
            .into_any_element()
    };
    let mut out: Vec<AnyElement> = t
        .nodes
        .iter()
        .map(|n| {
            label(
                to_px(
                    w,
                    PositionMm {
                        x: n.x_mm,
                        y: n.y_mm,
                    },
                ),
                n.name.clone(),
                colors.fg_muted,
            )
        })
        .collect();
    for (v, r) in t.vehicles.iter().zip(&plant.transport().vehicles) {
        if let Some((x, y)) = car_px(w, t, r) {
            out.push(label((x, y + 10.0), v.name.clone(), colors.fg));
        }
    }
    out
}
