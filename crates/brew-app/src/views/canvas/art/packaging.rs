//! Máquinas de la línea de envasado (ADR 0013): una caja con la banda debajo y un dibujo de lo
//! que hace cada una, en el estilo de ISO 10628-2 para máquinas sin símbolo propio.

use super::super::symbols::{Mark, circle, closed};
use super::{line, rect};

/// Botella de pie con la base en `y` y centrada en `x`.
fn bottle(x: f32, y: f32, h: f32) -> Mark {
    let w = h * 0.3;
    closed(vec![
        (x - w / 2.0, y),
        (x + w / 2.0, y),
        (x + w / 2.0, y - h * 0.6),
        (x + w / 6.0, y - h * 0.8),
        (x + w / 6.0, y - h),
        (x - w / 6.0, y - h),
        (x - w / 6.0, y - h * 0.8),
        (x - w / 2.0, y - h * 0.6),
    ])
}

pub fn art(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let belt = h * 0.85;
    let mut v = vec![
        rect(0.0, 0.0, w, belt),
        line(&[(0.0, h), (w, h)]),
        line(&[(0.0, belt), (0.0, h)]),
        line(&[(w, belt), (w, h)]),
    ];
    let (cx, base, bh) = (w / 2.0, belt * 0.9, belt * 0.5);
    match key {
        "enjuagadora" => {
            v.push(bottle(cx, base, bh));
            v.push(line(&[(cx, belt * 0.1), (cx, belt * 0.3)]));
            v.push(line(&[
                (cx - w * 0.1, belt * 0.2),
                (cx + w * 0.1, belt * 0.2),
            ]));
        }
        "llenadora" => {
            v.push(bottle(cx, base, bh));
            v.push(rect(cx - w * 0.06, belt * 0.08, cx + w * 0.06, belt * 0.3));
        }
        "tapadora" => {
            v.push(bottle(cx, base, bh));
            v.push(rect(cx - w * 0.1, belt * 0.18, cx + w * 0.1, belt * 0.32));
        }
        "etiquetadora" => {
            v.push(bottle(cx, base, bh));
            v.push(rect(
                cx - w * 0.09,
                base - bh * 0.45,
                cx + w * 0.09,
                base - bh * 0.2,
            ));
        }
        "codificadora" => {
            v.push(bottle(cx, base, bh));
            v.push(line(&[(w * 0.85, belt * 0.5), (cx + w * 0.12, belt * 0.5)]));
        }
        "inspeccion" => {
            v.push(bottle(cx, base, bh));
            v.push(circle((w * 0.8, belt * 0.25), belt * 0.12));
        }
        "encajonadora" => {
            v.push(rect(w * 0.25, belt * 0.4, w * 0.75, base));
            v.push(line(&[(w * 0.25, belt * 0.4), (w * 0.35, belt * 0.25)]));
            v.push(line(&[(w * 0.75, belt * 0.4), (w * 0.65, belt * 0.25)]));
        }
        "paletizadora" => {
            v.push(rect(w * 0.2, base - belt * 0.08, w * 0.8, base));
            v.push(rect(w * 0.25, belt * 0.5, w * 0.5, base - belt * 0.08));
            v.push(rect(w * 0.5, belt * 0.5, w * 0.75, base - belt * 0.08));
            v.push(rect(w * 0.37, belt * 0.25, w * 0.63, belt * 0.5));
        }
        _ => return None,
    }
    Some(v)
}
