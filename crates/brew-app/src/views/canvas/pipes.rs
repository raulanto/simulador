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

/// Las tuberías con estilo, en píxeles de la vista.
pub fn styled(w: &PlantWindow, plant: &Plant, cx: &App) -> Vec<Pipe> {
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
    plant
        .project
        .connections
        .iter()
        .filter(|c| !drawn_by_ely(c) && !c.style.hidden)
        .filter_map(|c| {
            let (a, b) = (
                side(&c.from.element_id, true)?,
                side(&c.to.element_id, false)?,
            );
            let mid = (a.0 + b.0) / 2.0;
            Some(Pipe {
                points: [a, (mid, a.1), (mid, b.1), b],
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
