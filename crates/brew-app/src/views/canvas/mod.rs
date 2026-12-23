//! Plano a escala: el `InfiniteCanvas` de Ely dibuja cuadrícula, reglas en mm, el contorno
//! real de cada equipo y las tuberías; la capa de `overlay` pone etiquetas, puertos y gestos.
//! Con la capa «Símbolos» el equipo se pinta como símbolo ISO 10628 y Ely solo lleva la caja
//! invisible a la que se enganchan las tuberías; con «Instrumentos», las burbujas ISA-5.1. El
//! dibujo del P&ID (hoja, áreas, señales, anotaciones y guías) va en sus propios módulos.

pub mod art;
mod bubbles;
mod controls;
mod drawing_input;
mod figure;
mod overlay;
mod pid_bar;
mod pid_draw;
mod pipe_marks;
mod pipes;
mod routes;
mod sheet_frame;
mod stroke;
mod symbol_turn;
pub mod symbols;

pub use controls::controls;

use brew_core::Plant;
use ely_gpui_component::canvas::{Frame, Guide, InfiniteCanvas, Link, Shape, ShapeKind};
use gpui::{App, Entity, IntoElement};

use crate::app::PlantWindow;
use crate::scale;

pub fn plant_canvas(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let shapes = plant.project.equipment.iter().map(|e| {
        let (dx, dy) = w.drag_offset_mm(&e.id);
        let (x, y) = scale::to_canvas(brew_core::PositionMm {
            x: e.position.x + dx,
            y: e.position.y + dy,
        });
        let frame = Frame::new(x, y, scale::len(e.size.width), scale::len(e.size.height));
        let kind = if w.show_symbols {
            ShapeKind::Text(Default::default())
        } else {
            ShapeKind::Rect
        };
        Shape::new(e.id.0.clone(), e.tag.clone(), kind, frame).hidden(!w.shows(plant, e))
    });
    // Ely no admite un enlace de un equipo a sí mismo; el dominio tampoco lo crea.
    let links = plant
        .project
        .connections
        .iter()
        .filter(|c| {
            w.pid.show_pipes && c.from.element_id != c.to.element_id && pipes::drawn_by_ely(c)
        })
        .map(|c| {
            Link::new(
                c.id.0.clone(),
                c.from.element_id.0.clone(),
                c.to.element_id.0.clone(),
            )
            .elbow()
        });
    let on_view = this.clone();
    // Guías del dibujo; la que se arrastra va donde está el puntero.
    let guides = plant
        .project
        .drawing
        .guides
        .iter()
        .enumerate()
        .filter(|_| w.pid.show_guides)
        .map(|(i, g)| {
            let at = match w.pid.guide_drag {
                Some((k, at)) if k == i => at,
                _ => g.at_mm,
            };
            if g.vertical {
                Guide::Vertical(scale::len(at))
            } else {
                Guide::Horizontal(scale::len(at))
            }
        });
    InfiniteCanvas::new("plano", w.viewport)
        .rulers()
        .guides(guides)
        .shapes(shapes)
        .links(links)
        .on_viewport(move |v, _, cx| {
            on_view.update(cx, |w, cx| {
                w.viewport = v;
                cx.notify();
            })
        })
        .layer(overlay::overlay(w, plant, this, cx))
}
