//! Trazos del dibujo P&ID en píxeles de la vista: líneas continuas o discontinuas, polígonos
//! con relleno tenue y los trazos de las líneas de señal ISA-5.1 (rayas dobles, cruces, «L»,
//! círculos u onda a lo largo de la línea).

use brew_core::drawing::SignalKind;
use gpui::{Bounds, Hsla, PathBuilder, Pixels, Window, point, px};

#[derive(Clone, Copy, PartialEq)]
pub enum Pattern {
    Solid,
    Dashed,
    Signal(SignalKind),
}

pub struct Stroke {
    pub points: Vec<(f32, f32)>,
    pub width: f32,
    pub color: Hsla,
    pub pattern: Pattern,
    pub closed: bool,
    /// Relleno del polígono cerrado.
    pub fill: Option<Hsla>,
}

impl Stroke {
    pub fn line(points: Vec<(f32, f32)>, width: f32, color: Hsla) -> Self {
        Self {
            points,
            width,
            color,
            pattern: Pattern::Solid,
            closed: false,
            fill: None,
        }
    }

    pub fn dashed(mut self) -> Self {
        self.pattern = Pattern::Dashed;
        self
    }

    pub fn closed(mut self, fill: Option<Hsla>) -> Self {
        self.closed = true;
        self.fill = fill;
        self
    }

    /// Rectángulo de (x0, y0) a (x1, y1).
    pub fn rect((x0, y0): (f32, f32), (x1, y1): (f32, f32), width: f32, color: Hsla) -> Self {
        Self::line(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)], width, color).closed(None)
    }
}

/// Paso entre marcas de una línea de señal, en px.
const STEP: f32 = 22.0;
/// Medio tamaño de una marca, en px.
const MARK: f32 = 4.0;

/// Puntos cada `STEP` px a lo largo de la polilínea, con su dirección unitaria.
fn along(points: &[(f32, f32)]) -> Vec<((f32, f32), (f32, f32))> {
    let mut out = Vec::new();
    let mut carry = STEP / 2.0;
    for p in points.windows(2) {
        let (dx, dy) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
        let len = dx.hypot(dy);
        if len < 1e-3 {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        let mut t = carry;
        while t < len {
            out.push(((p[0].0 + ux * t, p[0].1 + uy * t), (ux, uy)));
            t += STEP;
        }
        carry = t - len;
    }
    out
}

fn segment(
    window: &mut Window,
    at: &impl Fn((f32, f32)) -> gpui::Point<Pixels>,
    a: (f32, f32),
    b: (f32, f32),
    w: f32,
    color: Hsla,
) {
    let mut path = PathBuilder::stroke(px(w));
    path.move_to(at(a));
    path.line_to(at(b));
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// Las marcas de una línea de señal sobre `(x, y)` con dirección `(ux, uy)`.
fn signal_mark(
    window: &mut Window,
    at: &impl Fn((f32, f32)) -> gpui::Point<Pixels>,
    kind: SignalKind,
    ((x, y), (ux, uy)): ((f32, f32), (f32, f32)),
    w: f32,
    color: Hsla,
) {
    let (nx, ny) = (-uy, ux);
    let m = MARK;
    match kind {
        SignalKind::Pneumatic => {
            for off in [-2.5, 2.5] {
                let (cx, cy) = (x + ux * off, y + uy * off);
                let a = (cx - nx * m + ux * m * 0.6, cy - ny * m + uy * m * 0.6);
                let b = (cx + nx * m - ux * m * 0.6, cy + ny * m - uy * m * 0.6);
                segment(window, at, a, b, w, color);
            }
        }
        SignalKind::Capillary => {
            for s in [1.0, -1.0] {
                let a = (x - ux * m - nx * m * s, y - uy * m - ny * m * s);
                let b = (x + ux * m + nx * m * s, y + uy * m + ny * m * s);
                segment(window, at, a, b, w, color);
            }
        }
        SignalKind::Hydraulic => {
            let top = (x + nx * m, y + ny * m);
            segment(window, at, (x, y), top, w, color);
            segment(window, at, top, (top.0 + ux * m, top.1 + uy * m), w, color);
        }
        SignalKind::Software => {
            let mut path = PathBuilder::stroke(px(w));
            let r = m * 0.8;
            for k in 0..=12 {
                let t = k as f32 / 12.0 * std::f32::consts::TAU;
                let q = at((x + r * t.cos(), y + r * t.sin()));
                if k == 0 {
                    path.move_to(q);
                } else {
                    path.line_to(q);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }
        _ => {}
    }
}

/// La onda de una señal inalámbrica sobre la polilínea.
fn wave(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let mut phase = 0.0_f32;
    for p in points.windows(2) {
        let (dx, dy) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
        let len = dx.hypot(dy);
        if len < 1e-3 {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        let (nx, ny) = (-uy, ux);
        let mut t = 0.0;
        while t <= len {
            let a = (phase + t) / 12.0 * std::f32::consts::TAU;
            let o = a.sin() * MARK;
            out.push((p[0].0 + ux * t + nx * o, p[0].1 + uy * t + ny * o));
            t += 2.0;
        }
        phase += len;
    }
    out
}

pub fn paint(strokes: &[Stroke], bounds: Bounds<Pixels>, window: &mut Window) {
    let at = |(x, y): (f32, f32)| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
    for s in strokes {
        let points = match s.pattern {
            Pattern::Signal(SignalKind::Wireless) => wave(&s.points),
            _ => s.points.clone(),
        };
        let Some(first) = points.first() else {
            continue;
        };
        if let Some(fill) = s.fill.filter(|_| points.len() >= 3) {
            let mut path = PathBuilder::fill();
            path.move_to(at(*first));
            for q in &points[1..] {
                path.line_to(at(*q));
            }
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, fill);
            }
        }
        let mut path = PathBuilder::stroke(px(s.width));
        if matches!(
            s.pattern,
            Pattern::Dashed | Pattern::Signal(SignalKind::Electric)
        ) {
            path = path.dash_array(&[px(6.0), px(4.0)]);
        }
        path.move_to(at(*first));
        for q in &points[1..] {
            path.line_to(at(*q));
        }
        if s.closed {
            path.line_to(at(*first));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, s.color);
        }
        if let Pattern::Signal(kind) = s.pattern {
            for m in along(&s.points) {
                signal_mark(window, &at, kind, m, s.width, s.color);
            }
        }
    }
}
