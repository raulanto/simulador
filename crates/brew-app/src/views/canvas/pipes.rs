//! Tuberías pintadas a mano por su recorrido (quiebres o codo): color del servicio según
//! ISO 20560-1 (o el del estilo propio), grosor del diámetro exterior a escala (o el del estilo),
//! punteado y una flecha con el sentido del flujo. Las señales sin estilo las dibuja Ely.

use brew_core::piping::route as domain;
use brew_core::style::orient;
use brew_core::{Connection, Line, PipeStyle, Plant, PositionMm};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{App, Bounds, Hsla, PathBuilder, Pixels, Window, point, px};

use crate::app::PlantWindow;
use crate::scale;
use crate::theme::user_color;

/// Lo que dibuja Ely: señales sin estilo propio.
pub fn drawn_by_ely(c: &Connection) -> bool {
    c.spec.is_none() && c.style == PipeStyle::default()
}

pub struct Pipe {
    points: Vec<(f32, f32)>,
    width: f32,
    color: Hsla,
    dashed: bool,
    arrow: bool,
}

/// Trazo de la tubería que se está trazando con clics: de la salida por los quiebres hasta el
/// puntero, punteado.
pub fn draft(w: &PlantWindow, plant: &Plant, cx: &App) -> Option<super::stroke::Stroke> {
    let (from, points) = w.wiring_points()?;
    let e = plant.project.equipment(&from.element_id)?;
    let (start, _) = orient::port_point(e, true, 0.5, (0.0, 0.0));
    let view = w.viewport;
    let px = |p: PositionMm| view.to_view(scale::to_canvas(p));
    let line: Vec<_> = std::iter::once(start)
        .chain(points.iter().copied())
        .chain(w.pid.hover)
        .map(px)
        .collect();
    let accent = cx.theme().colors.accent;
    Some(super::stroke::Stroke::line(line, 2.0, accent).dashed())
}

/// Recorrido de la tubería en píxeles de la vista, con el arrastre en curso (de un equipo o de
/// un quiebre). `None` si uno de los dos extremos está oculto.
pub fn route(w: &PlantWindow, plant: &Plant, c: &Connection) -> Option<Vec<(f32, f32)>> {
    let view = w.viewport;
    let end = |id, out: bool| {
        let e = plant.project.equipment(id)?;
        if !w.shows(plant, e) {
            return None;
        }
        Some(orient::port_point(e, out, 0.5, w.drag_offset_mm(&e.id)))
    };
    let ((a, sa), (b, sb)) = (
        end(&c.from.element_id, true)?,
        end(&c.to.element_id, false)?,
    );
    let mut waypoints = c.spec.as_ref().map_or(vec![], |s| s.waypoints.clone());
    for (i, p) in waypoints.iter_mut().enumerate() {
        let (dx, dy) = w.waypoint_offset(&c.id, i);
        p.x += dx;
        p.y += dy;
    }
    Some(
        domain::between(a, sa, b, sb, &waypoints)
            .into_iter()
            .map(|p| view.to_view(scale::to_canvas(p)))
            .collect(),
    )
}

/// El punto a `pct` % del largo del recorrido.
pub fn along(points: &[(f32, f32)], pct: f64) -> (f32, f32) {
    let len = |a: (f32, f32), b: (f32, f32)| ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let total: f32 = points.windows(2).map(|p| len(p[0], p[1])).sum();
    let mut left = total * (pct.clamp(0.0, 100.0) as f32) / 100.0;
    for p in points.windows(2) {
        let l = len(p[0], p[1]);
        if left <= l && l > 0.0 {
            let t = left / l;
            return (
                p[0].0 + t * (p[1].0 - p[0].0),
                p[0].1 + t * (p[1].1 - p[0].1),
            );
        }
        left -= l;
    }
    points.last().copied().unwrap_or_default()
}

/// Mitad del tramo más largo y su dirección: donde van la flecha y la etiqueta.
pub fn longest(points: &[(f32, f32)]) -> Option<((f32, f32), (f32, f32))> {
    points
        .windows(2)
        .max_by(|a, b| {
            let l = |p: &[(f32, f32)]| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
            l(a).total_cmp(&l(b))
        })
        .map(|p| {
            let (dx, dy) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
            let l = dx.hypot(dy).max(1e-3);
            (
                ((p[0].0 + p[1].0) / 2.0, (p[0].1 + p[1].1) / 2.0),
                (dx / l, dy / l),
            )
        })
}

/// Las tuberías que pinta la app, en píxeles de la vista.
pub fn styled(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<Pipe> {
    let view = w.viewport;
    let p = &plant.project;
    p.connections
        .iter()
        .filter(|c| w.pid.show_pipes && !drawn_by_ely(c) && !c.style.hidden)
        .filter_map(|c| {
            let spec = c.spec.as_ref();
            let od_mm = spec
                .and_then(|s| p.pipe_class(&s.class_id)?.standard.dims(s.dn))
                .map_or(0.0, |d| d.0);
            let mm = if c.style.width_mm > 0.0 {
                c.style.width_mm
            } else {
                od_mm
            };
            let color = c
                .style
                .color
                .map(user_color)
                .or_else(|| spec.map(|s| crate::views::piping::service_color(s.service, cx)));
            let selected = w.selected_pipe.as_ref() == Some(&c.id);
            let width = (scale::len(mm) * view.zoom).max(if selected { 3.0 } else { 1.5 });
            Some(Pipe {
                points: route(w, plant, c)?,
                width,
                color: color.unwrap_or(cx.theme().colors.fg_muted),
                dashed: c.style.line == Line::Dashed,
                arrow: spec.is_some(),
            })
        })
        .collect()
}

pub fn paint(pipes: &[Pipe], bounds: Bounds<Pixels>, window: &mut Window) {
    let at = |(x, y): (f32, f32)| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
    for p in pipes {
        let Some(first) = p.points.first() else {
            continue;
        };
        let mut path = PathBuilder::stroke(px(p.width));
        if p.dashed {
            path = path.dash_array(&[px(p.width * 3.0), px(p.width * 2.0)]);
        }
        path.move_to(at(*first));
        for q in &p.points[1..] {
            path.line_to(at(*q));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, p.color);
        }
        let Some(((x, y), (dx, dy))) = longest(&p.points).filter(|_| p.arrow) else {
            continue;
        };
        // Flecha del sentido del flujo: triángulo sobre la mitad del tramo más largo.
        let s = (p.width * 2.5).max(7.0);
        let (nx, ny) = (-dy, dx);
        let tip = (x + dx * s, y + dy * s);
        let left = (
            x - dx * s * 0.2 + nx * s * 0.7,
            y - dy * s * 0.2 + ny * s * 0.7,
        );
        let right = (
            x - dx * s * 0.2 - nx * s * 0.7,
            y - dy * s * 0.2 - ny * s * 0.7,
        );
        let mut arrow = PathBuilder::fill();
        arrow.move_to(at(tip));
        arrow.line_to(at(left));
        arrow.line_to(at(right));
        arrow.close();
        if let Ok(path) = arrow.build() {
            window.paint_path(path, p.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{along, longest};

    #[test]
    fn along_walks_the_route_by_length() {
        let p = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (20.0, 10.0)];
        assert_eq!(along(&p, 0.0), (0.0, 0.0));
        assert_eq!(along(&p, 50.0), (10.0, 5.0));
        assert_eq!(along(&p, 100.0), (20.0, 10.0));
        let l = longest(&[(0.0, 0.0), (2.0, 0.0), (2.0, 10.0)]);
        assert_eq!(l, Some(((2.0, 5.0), (0.0, 1.0))));
    }
}
