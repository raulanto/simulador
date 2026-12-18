//! Entidades en el diagrama, como en Arena: cada una es un punto (un cuadrito si lleva un lote de
//! material) que recorre la flecha de un nodo al siguiente y espera en fila junto al nodo.

use std::collections::HashMap;
use std::time::Instant;

use brew_core::{Plant, Sequence};
use gpui::{Bounds, Hsla, PathBuilder, Pixels, Window, point, px};

use super::layout::Node;
use crate::app::sequence_window::SequenceWindow;

/// Segundos de reloj que tarda una entidad en recorrer una flecha.
const TRAVEL_S: f32 = 0.6;

/// De dónde viene cada entidad y cuándo llegó a su nodo actual.
pub type Trails = HashMap<u32, (Option<usize>, usize, Instant)>;

pub struct Dot {
    pub at: (f32, f32),
    pub lot: bool,
    pub busy: bool,
}

/// Puntos en px de vista y si alguno sigue en camino (hay que pedir otro cuadro).
pub fn dots(
    w: &SequenceWindow,
    plant: &Plant,
    seq: &Sequence,
    nodes: &[Node],
    still: bool,
) -> (Vec<Dot>, bool) {
    let Some(run) = plant
        .run()
        .filter(|r| r.sequence_id == seq.id && !r.status.is_over())
    else {
        w.trails.borrow_mut().clear();
        return (Vec::new(), false);
    };
    let view = w.viewport;
    let center = |i: usize| {
        nodes.iter().find(|n| n.step == Some(i)).map(|n| {
            let (x, y) = view.to_view((n.frame.x, n.frame.y));
            (x, y, n.frame.w * view.zoom, n.frame.h * view.zoom)
        })
    };
    let now = Instant::now();
    let mut trails = w.trails.borrow_mut();
    trails.retain(|id, _| run.entities().any(|(_, e)| e.id == *id));
    let mut out = Vec::new();
    let mut moving = false;
    let mut slots: HashMap<(usize, bool), usize> = HashMap::new();
    for (step, e) in run.entities() {
        let Some((x, y, bw, bh)) = center(step) else {
            continue;
        };
        let trail = trails.entry(e.id).or_insert((e.from, step, now));
        if trail.1 != step {
            *trail = (e.from, step, now);
        }
        let slot = slots.entry((step, e.seized)).or_default();
        let k = *slot as f32;
        *slot += 1;
        let r = 5.0_f32.max(6.0 * view.zoom);
        // Usando el recurso: dentro del nodo, abajo; en cola: en fila a la izquierda.
        let rest = if e.seized {
            (x + r * 1.5 + k * r * 2.4, y + bh - r * 1.6)
        } else {
            (x - r * 1.6 - k * r * 2.4, y + bh * 0.25)
        };
        let t = if still {
            1.0
        } else {
            (now - trail.2).as_secs_f32() / TRAVEL_S
        };
        let at = match trail.0.and_then(center) {
            Some((fx, fy, fw, fh)) if t < 1.0 => {
                moving = true;
                let (sx, sy) = (fx + fw / 2.0, fy + fh);
                let (ex, ey) = (x + bw / 2.0, y);
                // Primero baja por la flecha, al final se acomoda en su lugar.
                let e = t * t * (3.0 - 2.0 * t);
                let (px_, py_) = (sx + (ex - sx) * e, sy + (ey - sy) * e);
                (px_ + (rest.0 - ex) * e * e, py_ + (rest.1 - ey) * e * e)
            }
            _ => rest,
        };
        out.push(Dot {
            at,
            lot: e.lot.is_some(),
            busy: e.seized,
        });
    }
    (out, moving)
}

pub fn paint(
    dots: &[Dot],
    zoom: f32,
    at: Bounds<Pixels>,
    busy: Hsla,
    queued: Hsla,
    edge: Hsla,
    window: &mut Window,
) {
    let r = 5.0_f32.max(6.0 * zoom);
    for d in dots {
        let (x, y) = (at.origin.x + px(d.at.0), at.origin.y + px(d.at.1));
        let corners: Vec<(f32, f32)> = if d.lot {
            vec![(-r, -r), (r, -r), (r, r), (-r, r)]
        } else {
            (0..20)
                .map(|k| {
                    let a = k as f32 / 20.0 * std::f32::consts::TAU;
                    (r * a.cos(), r * a.sin())
                })
                .collect()
        };
        let draw = |mut path: PathBuilder, color: Hsla, window: &mut Window| {
            path.move_to(point(x + px(corners[0].0), y + px(corners[0].1)));
            for c in &corners[1..] {
                path.line_to(point(x + px(c.0), y + px(c.1)));
            }
            path.close();
            if let Ok(p) = path.build() {
                window.paint_path(p, color);
            }
        };
        draw(
            PathBuilder::fill(),
            if d.busy { busy } else { queued },
            window,
        );
        draw(PathBuilder::stroke(px(1.5)), edge, window);
    }
}
