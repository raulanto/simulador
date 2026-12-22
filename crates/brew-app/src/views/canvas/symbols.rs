//! Símbolos de equipo según ISO 10628-2 e ISA-5.1, dibujados con trazos dentro del marco real
//! del equipo, así que salen a escala: recipientes con sus cabezas, bomba centrífuga, válvulas de
//! bola, mariposa y solenoide, intercambiador de placas, resistencia, ventilador con motor,
//! enfriador y difusor.

use brew_core::{Equipment, EquipmentKind, Project};
use gpui::{Bounds, Hsla, PathBuilder, Pixels, Window, point, px};
use std::f32::consts::{PI, TAU};

pub(super) type Pt = (f32, f32);

/// Un trazo: cerrado se rellena con el fondo antes del contorno.
pub struct Mark {
    pub(super) pts: Vec<Pt>,
    pub(super) closed: bool,
}

pub(super) fn open(pts: Vec<Pt>) -> Mark {
    Mark { pts, closed: false }
}

pub(super) fn closed(pts: Vec<Pt>) -> Mark {
    Mark { pts, closed: true }
}

pub(super) fn arc(c: Pt, r: Pt, a0: f32, a1: f32) -> impl Iterator<Item = Pt> {
    const N: usize = 20;
    (0..=N).map(move |k| {
        let a = a0 + (a1 - a0) * k as f32 / N as f32;
        (c.0 + r.0 * a.cos(), c.1 + r.1 * a.sin())
    })
}

pub(super) fn circle(c: Pt, r: f32) -> Mark {
    closed(arc(c, (r, r), 0.0, TAU).collect())
}

/// Recipiente vertical: `top` y `bottom` dicen la forma de cada cabeza.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Head {
    Flat,
    Dished,
    Cone,
}

pub(super) fn vessel(w: f32, h: f32, top: Head, bottom: Head) -> Vec<Mark> {
    let dish = (w * 0.25).min(h * 0.2);
    let cone = (w * 0.6).min(h * 0.35);
    let mut pts: Vec<Pt> = Vec::new();
    let top_y = if top == Head::Flat { 0.0 } else { dish };
    match top {
        Head::Dished => pts.extend(arc((w / 2.0, dish), (w / 2.0, dish), PI, TAU)),
        _ => pts.extend([(0.0, 0.0), (w, 0.0)]),
    }
    match bottom {
        Head::Flat => pts.extend([(w, h), (0.0, h)]),
        Head::Dished => {
            pts.push((w, h - dish));
            pts.extend(arc((w / 2.0, h - dish), (w / 2.0, dish), 0.0, PI));
        }
        Head::Cone => pts.extend([
            (w, h - cone),
            (w / 2.0 + w * 0.06, h),
            (w / 2.0 - w * 0.06, h),
            (0.0, h - cone),
        ]),
    }
    pts.push((0.0, top_y));
    vec![closed(pts)]
}

pub(super) fn pump(w: f32, h: f32) -> Vec<Mark> {
    let r = (w.min(h) / 2.0) * 0.8;
    let c = (w / 2.0, h / 2.0);
    // Descarga tangente arriba a la derecha, como en ISO 10628-2.
    vec![
        open(vec![
            (c.0 - r * 0.7, c.1 + r * 0.7),
            (c.0 - r, h),
            (c.0 + r, h),
            (c.0 + r * 0.7, c.1 + r * 0.7),
        ]),
        circle(c, r),
        open(vec![(c.0, c.1 - r), (w, c.1 - r)]),
        open(vec![
            (c.0 - r * 0.45, c.1 - r * 0.45),
            (c.0 + r * 0.55, c.1),
            (c.0 - r * 0.45, c.1 + r * 0.45),
        ]),
    ]
}

pub(super) fn bowtie(w: f32, h: f32) -> Mark {
    let (t, b) = (h * 0.2, h * 0.8);
    closed(vec![
        (0.0, t),
        (w / 2.0, h / 2.0),
        (w, t),
        (w, b),
        (w / 2.0, h / 2.0),
        (0.0, b),
    ])
}

/// `kind` y `actuator` son los del diseño del tipo, en minúsculas.
pub(super) fn valve(kind: &str, actuator: &str, w: f32, h: f32) -> Vec<Mark> {
    let c = (w / 2.0, h / 2.0);
    let mut marks = if kind.contains("mariposa") {
        let r = h * 0.3;
        vec![
            open(vec![(w * 0.3, h * 0.2), (w * 0.3, h * 0.8)]),
            open(vec![(w * 0.7, h * 0.2), (w * 0.7, h * 0.8)]),
            open(vec![(c.0 - r * 0.7, c.1 + r), (c.0 + r * 0.7, c.1 - r)]),
            circle(c, h * 0.05),
        ]
    } else {
        let mut v = vec![bowtie(w, h)];
        if kind.contains("bola") || kind.is_empty() {
            v.push(circle(c, h * 0.14));
        }
        v
    };
    // Actuador: solenoide con su caja (ISA-5.1 «S»), los demás con un diafragma.
    let stem = vec![(c.0, c.1), (c.0, h * 0.08)];
    if actuator.contains("solen") {
        marks.push(open(stem));
        let s = w.min(h) * 0.12;
        marks.push(closed(vec![
            (c.0 - s, 0.0),
            (c.0 + s, 0.0),
            (c.0 + s, h * 0.08),
            (c.0 - s, h * 0.08),
        ]));
        marks.push(open(vec![
            (c.0 + s * 0.5, s * 0.1),
            (c.0 - s * 0.5, s * 0.1),
            (c.0 - s * 0.5, h * 0.04),
            (c.0 + s * 0.5, h * 0.04),
            (c.0 + s * 0.5, h * 0.075),
            (c.0 - s * 0.5, h * 0.075),
        ]));
    } else if !actuator.is_empty() && !actuator.contains("manual") {
        marks.push(open(stem));
        marks.push(open(
            arc((c.0, h * 0.1), (w * 0.18, h * 0.08), PI, TAU).collect(),
        ));
    }
    marks
}

pub(super) fn plate_exchanger(w: f32, h: f32) -> Vec<Mark> {
    let mut v = vec![closed(vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)])];
    v.extend((1..8).map(|k| {
        let x = w * k as f32 / 8.0;
        open(vec![(x, h * 0.1), (x, h * 0.9)])
    }));
    v.push(open(vec![(0.0, h), (w, 0.0)]));
    v
}

pub(super) fn zigzag(x0: f32, x1: f32, y: f32, amp: f32, n: usize) -> Mark {
    open(
        (0..=n)
            .map(|k| {
                let x = x0 + (x1 - x0) * k as f32 / n as f32;
                let dy = match k % 4 {
                    1 => -amp,
                    3 => amp,
                    _ => 0.0,
                };
                (x, y + dy)
            })
            .collect(),
    )
}

pub(super) fn heater(w: f32, h: f32) -> Vec<Mark> {
    vec![
        closed(vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]),
        zigzag(w * 0.1, w * 0.9, h / 2.0, h * 0.25, 12),
    ]
}

pub(super) fn fan(w: f32, h: f32) -> Vec<Mark> {
    let r = w.min(h) / 2.0 * 0.85;
    let c = (w / 2.0, h / 2.0);
    let blade = |a: f32| {
        closed(vec![
            c,
            (
                c.0 + r * 0.9 * (a - 0.3).cos(),
                c.1 + r * 0.9 * (a - 0.3).sin(),
            ),
            (
                c.0 + r * 0.9 * (a + 0.3).cos(),
                c.1 + r * 0.9 * (a + 0.3).sin(),
            ),
        ])
    };
    vec![
        circle(c, r),
        blade(-PI / 2.0),
        blade(PI / 6.0),
        blade(5.0 * PI / 6.0),
    ]
}

pub(super) fn chiller(w: f32, h: f32) -> Vec<Mark> {
    let c = (w / 2.0, h / 2.0);
    let r = w.min(h) * 0.25;
    let mut v = vec![closed(vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)])];
    // Copo: el enfriamiento, más el serpentín de evaporación.
    v.extend((0..3).map(|k| {
        let a = PI * k as f32 / 3.0;
        open(vec![
            (c.0 - r * a.cos(), c.1 - r * a.sin()),
            (c.0 + r * a.cos(), c.1 + r * a.sin()),
        ])
    }));
    v.push(zigzag(w * 0.1, w * 0.9, h * 0.85, h * 0.06, 12));
    v
}

pub(super) fn sparger(w: f32, h: f32) -> Vec<Mark> {
    let y = h / 2.0;
    let mut v = vec![open(vec![(0.0, y), (w, y)])];
    let r = h.min(w) * 0.08;
    v.extend((1..6).map(|k| circle((w * k as f32 / 6.0, y - r * 2.5), r)));
    v
}

/// El símbolo del equipo `e` en su marco de `w` × `h` px, girado y espejado como el equipo
/// (se dibuja sin girar y se lleva al marco girado).
pub fn symbol(e: &Equipment, project: &Project, w: f32, h: f32) -> Vec<Mark> {
    let quarters = (e.style.rotation / 90) % 4;
    let (w0, h0) = if quarters % 2 == 1 { (h, w) } else { (w, h) };
    let mut marks = upright(e, project, w0, h0);
    for m in &mut marks {
        for p in &mut m.pts {
            *p = super::symbol_turn::turn(*p, (w0, h0), quarters, e.style.mirrored);
        }
    }
    marks
}

fn upright(e: &Equipment, project: &Project, w: f32, h: f32) -> Vec<Mark> {
    // Colocado desde el banco: su dibujo propio.
    if let Some(key) = &e.style.symbol {
        return super::art::art(key, w, h);
    }
    let design = project.component_of(e).map(|c| &c.design);
    let lower = |f: fn(&brew_core::catalog::Design) -> &String| {
        design.map_or(String::new(), |d| f(d).to_lowercase())
    };
    draw(
        e.kind,
        &lower(|d| &d.valve_type),
        &lower(|d| &d.actuator),
        w,
        h,
    )
}

fn draw(kind: EquipmentKind, valve_type: &str, actuator: &str, w: f32, h: f32) -> Vec<Mark> {
    match kind {
        EquipmentKind::Tank => vessel(w, h, Head::Flat, Head::Dished),
        EquipmentKind::Fermenter => vessel(w, h, Head::Dished, Head::Cone),
        EquipmentKind::BrightTank => vessel(w, h, Head::Dished, Head::Dished),
        EquipmentKind::Pump => pump(w, h),
        EquipmentKind::Valve => valve(valve_type, actuator, w, h),
        EquipmentKind::HeatExchanger => plate_exchanger(w, h),
        EquipmentKind::Heater => heater(w, h),
        EquipmentKind::ExhaustFan => fan(w, h),
        EquipmentKind::Chiller => chiller(w, h),
        EquipmentKind::Sparger => sparger(w, h),
        EquipmentKind::Generic => vec![closed(vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)])],
    }
}

/// Pinta las marcas en `at`: rellenos con `bg` y contornos con `ink`.
pub fn paint(
    marks: &[Mark],
    at: Bounds<Pixels>,
    bg: Hsla,
    ink: Hsla,
    width: f32,
    window: &mut Window,
) {
    let p = |(x, y): Pt| point(at.origin.x + px(x), at.origin.y + px(y));
    for m in marks {
        let Some((first, rest)) = m.pts.split_first() else {
            continue;
        };
        if m.closed && m.pts.len() > 2 {
            let mut fill = PathBuilder::fill();
            fill.move_to(p(*first));
            rest.iter().for_each(|q| fill.line_to(p(*q)));
            fill.close();
            if let Ok(path) = fill.build() {
                window.paint_path(path, bg);
            }
        }
        let mut line = PathBuilder::stroke(px(width));
        line.move_to(p(*first));
        rest.iter().for_each(|q| line.line_to(p(*q)));
        if m.closed {
            line.close();
        }
        if let Ok(path) = line.build() {
            window.paint_path(path, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_draws_inside_its_frame() {
        let valves = [
            ("bola", "manual"),
            ("mariposa", "neumático"),
            ("bola", "solenoide"),
        ];
        let all = EquipmentKind::ALL
            .iter()
            .map(|k| (*k, "", ""))
            .chain(valves.iter().map(|(v, a)| (EquipmentKind::Valve, *v, *a)));
        for (kind, v, a) in all {
            let marks = draw(kind, v, a, 80.0, 120.0);
            assert!(!marks.is_empty(), "{kind:?}");
            for m in &marks {
                for (x, y) in &m.pts {
                    assert!(
                        (-0.5..=80.5).contains(x) && (-0.5..=120.5).contains(y),
                        "{kind:?} {x} {y}"
                    );
                }
            }
        }
    }
}
