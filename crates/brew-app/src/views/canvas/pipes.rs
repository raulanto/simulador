//! Tuberías con aspecto propio (color, grosor o punteado), pintadas a mano en codo: de la
//! derecha del equipo de origen a la izquierda del de destino. Las demás las dibuja Ely.

use brew_core::{Connection, Line, PipeStyle, Plant};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{App, Bounds, Hsla, PathBuilder, Pixels, Window, point, px};

use crate::app::PlantWindow;
use crate::scale;
use crate::theme::user_color;

/// Lo que dibuja Ely: sin estilo propio y visible.
pub fn drawn_by_ely(c: &Connection) -> bool {
    c.style == PipeStyle::default()
}

pub struct Pipe {
    points: [(f32, f32); 4],
    width: f32,
    color: Hsla,
    dashed: bool,
}

/// Recorrido en codo de la tubería, en píxeles de la vista: de la derecha del equipo de origen
/// a la izquierda del de destino. `None` si uno de los dos está oculto.
pub fn route(w: &PlantWindow, plant: &Plant, c: &Connection) -> Option<[(f32, f32); 4]> {
    let view = w.viewport;
    let side = |id, right: bool| {
        let e = plant.project.equipment(id)?;
        if e.style.hidden {
            return None;
        }
        let (dx, dy) = w.drag_offset_mm(&e.id);
        let x = e.position.x + dx + if right { e.size.width } else { 0.0 };
        let y = e.position.y + dy + e.size.height / 2.0;
        Some(view.to_view(scale::to_canvas(brew_core::PositionMm { x, y })))
    };
    let (a, b) = (
        side(&c.from.element_id, true)?,
        side(&c.to.element_id, false)?,
    );
    let mid = (a.0 + b.0) / 2.0;
    Some([a, (mid, a.1), (mid, b.1), b])
}

/// El punto a `pct` % del largo del recorrido.
pub fn along(points: &[(f32, f32); 4], pct: f64) -> (f32, f32) {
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
    points[3]
}

/// Las tuberías con estilo, en píxeles de la vista.
pub fn styled(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<Pipe> {
    let view = w.viewport;
    plant
        .project
        .connections
        .iter()
        .filter(|c| !drawn_by_ely(c) && !c.style.hidden)
        .filter_map(|c| {
            Some(Pipe {
                points: route(w, plant, c)?,
                width: (c.style.width_mm as f32 * view.zoom).max(1.5),
                color: c.style.color.map_or(cx.theme().colors.fg_muted, user_color),
                dashed: c.style.line == Line::Dashed,
            })
        })
        .collect()
}

pub fn paint(pipes: &[Pipe], bounds: Bounds<Pixels>, window: &mut Window) {
    let at = |(x, y): (f32, f32)| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
    for p in pipes {
        let mut path = PathBuilder::stroke(px(p.width));
        if p.dashed {
            path = path.dash_array(&[px(p.width * 3.0), px(p.width * 2.0)]);
        }
        path.move_to(at(p.points[0]));
        for q in &p.points[1..] {
            path.line_to(at(*q));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, p.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::along;

    #[test]
    fn along_walks_the_elbow_by_length() {
        let p = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (20.0, 10.0)];
        assert_eq!(along(&p, 0.0), (0.0, 0.0));
        assert_eq!(along(&p, 50.0), (10.0, 5.0));
        assert_eq!(along(&p, 100.0), (20.0, 10.0));
    }
}
