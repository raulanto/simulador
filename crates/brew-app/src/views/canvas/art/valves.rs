//! Válvulas (ISO 10628-2): el cuerpo de moño con lo que distingue a cada una, y los
//! actuadores (diafragma, pistón, motor, solenoide, volante).

use super::super::symbols::{Mark, arc, bowtie, closed, open};
use super::{dot, line, rect};
use std::f32::consts::{PI, TAU};

/// Diafragma del actuador sobre el vástago.
fn diaphragm(w: f32, h: f32) -> Vec<Mark> {
    let c = w / 2.0;
    vec![
        line(&[(c, h / 2.0), (c, h * 0.12)]),
        closed(arc((c, h * 0.12), (w * 0.2, h * 0.1), PI, TAU).collect()),
    ]
}

fn stem_box(w: f32, h: f32, label_box: bool) -> Vec<Mark> {
    let c = w / 2.0;
    let s = w.min(h) * 0.12;
    let mut v = vec![
        line(&[(c, h / 2.0), (c, h * 0.2)]),
        rect(c - s, 0.0, c + s, h * 0.2),
    ];
    if label_box {
        v.push(line(&[(c - s, h * 0.2), (c + s, 0.0)]));
    }
    v
}

pub fn art(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    let body = || vec![bowtie(w, h)];
    let with = |extra: Vec<Mark>| {
        let mut v = body();
        v.extend(extra);
        v
    };
    Some(match key {
        "valvula-compuerta" | "valvula-volante" => {
            let mut v = with(vec![line(&[(c.0, c.1), (c.0, h * 0.1)])]);
            if key == "valvula-volante" {
                v.push(line(&[(c.0 - w * 0.2, h * 0.1), (c.0 + w * 0.2, h * 0.1)]));
            } else {
                v.push(line(&[
                    (c.0 - w * 0.08, h * 0.1),
                    (c.0 + w * 0.08, h * 0.1),
                ]));
            }
            v
        }
        "valvula-globo" => with(vec![
            dot(c, h * 0.14),
            line(&[
                (c.0 - h * 0.1, c.1 - h * 0.1),
                (c.0 + h * 0.1, c.1 + h * 0.1),
            ]),
        ]),
        "valvula-bola" | "fcv" => with(vec![dot(c, h * 0.14)]),
        "valvula-bola-motor" => {
            let mut v = with(vec![dot(c, h * 0.14)]);
            v.extend(stem_box(w, h, false));
            v
        }
        "valvula-mariposa" | "valvula-mariposa-diafragma" => {
            let r = h * 0.3;
            let mut v = vec![
                line(&[(w * 0.3, h * 0.25), (w * 0.3, h * 0.8)]),
                line(&[(w * 0.7, h * 0.25), (w * 0.7, h * 0.8)]),
                line(&[(c.0 - r * 0.7, c.1 + r), (c.0 + r * 0.7, c.1 - r)]),
            ];
            if key.ends_with("diafragma") {
                v.extend(diaphragm(w, h));
            }
            v
        }
        "valvula-retencion" => vec![
            closed(vec![(0.0, h * 0.2), (w / 2.0, h / 2.0), (0.0, h * 0.8)]),
            line(&[(w / 2.0, h * 0.2), (w / 2.0, h * 0.8)]),
            line(&[(w / 2.0, h / 2.0), (w, h / 2.0)]),
        ],
        "valvula-control" => {
            let mut v = body();
            v.extend(diaphragm(w, h));
            v
        }
        "valvula-control-piston" => {
            let mut v = body();
            v.push(line(&[(c.0, c.1), (c.0, h * 0.2)]));
            v.push(rect(c.0 - w * 0.15, 0.0, c.0 + w * 0.15, h * 0.2));
            v
        }
        "valvula-control-motor" => {
            let mut v = body();
            v.push(line(&[(c.0, c.1), (c.0, h * 0.28)]));
            v.push(super::super::symbols::circle((c.0, h * 0.15), h * 0.14));
            v
        }
        "valvula-solenoide" => {
            let mut v = body();
            v.extend(stem_box(w, h, true));
            v
        }
        "valvula-alivio" | "valvula-presion-vacio" | "psv-disco" => {
            // Ángulo: entrada abajo, salida a un lado, resorte arriba.
            let mut v = vec![
                closed(vec![(c.0 - w * 0.2, h), (c.0, c.1), (c.0 + w * 0.2, h)]),
                closed(vec![(w, c.1 - h * 0.2), (c.0, c.1), (w, c.1 + h * 0.2)]),
                super::super::symbols::zigzag(
                    c.0 - w * 0.12,
                    c.0 + w * 0.12,
                    h * 0.22,
                    h * 0.06,
                    8,
                ),
                line(&[(c.0, c.1), (c.0, h * 0.05)]),
            ];
            if key == "valvula-presion-vacio" {
                v.push(rect(c.0 - w * 0.15, 0.0, c.0 + w * 0.15, h * 0.1));
            }
            if key == "psv-disco" {
                v.push(line(&[(c.0 - w * 0.2, h * 0.9), (c.0 + w * 0.2, h * 0.9)]));
            }
            v
        }
        "valvula-aguja" => with(vec![
            line(&[(c.0, c.1), (c.0, h * 0.05)]),
            closed(vec![
                (c.0 - w * 0.06, h * 0.3),
                (c.0, c.1),
                (c.0 + w * 0.06, h * 0.3),
            ]),
        ]),
        "valvula-3-vias" => vec![
            bowtie(w, h),
            closed(vec![(c.0 - h * 0.3, h), (c.0, c.1), (c.0 + h * 0.3, h)]),
        ],
        "valvula-4-vias" => vec![
            bowtie(w, h),
            closed(vec![(c.0 - h * 0.3, h), (c.0, c.1), (c.0 + h * 0.3, h)]),
            closed(vec![(c.0 - h * 0.3, 0.0), (c.0, c.1), (c.0 + h * 0.3, 0.0)]),
        ],
        "valvula-macho" => with(vec![rect(
            c.0 - w * 0.08,
            c.1 - h * 0.15,
            c.0 + w * 0.08,
            c.1 + h * 0.15,
        )]),
        "valvula-diafragma" => with(vec![open(
            arc((c.0, c.1), (w * 0.22, h * 0.15), PI, TAU).collect(),
        )]),
        "valvula-compuerta-nc" => vec![
            closed(vec![
                (0.0, h * 0.2),
                (w / 2.0, h / 2.0),
                (w, h * 0.2),
                (w, h * 0.8),
                (w / 2.0, h / 2.0),
                (0.0, h * 0.8),
            ]),
            closed(vec![(0.0, h * 0.2), (w / 2.0, h / 2.0), (0.0, h * 0.8)]),
            closed(vec![(w, h * 0.2), (w / 2.0, h / 2.0), (w, h * 0.8)]),
        ],
        "valvula-angulo" => vec![
            closed(vec![(0.0, h * 0.3), (c.0, c.1), (0.0, h * 0.7)]),
            closed(vec![(c.0 - w * 0.2, h), (c.0, c.1), (c.0 + w * 0.2, h)]),
            line(&[(c.0, c.1), (c.0, h * 0.1)]),
        ],
        "valvula-guillotina" => with(vec![
            line(&[(c.0, h * 0.85), (c.0, 0.0)]),
            rect(c.0 - w * 0.1, 0.0, c.0 + w * 0.1, h * 0.12),
        ]),
        "valvula-pinza" => vec![
            rect(w * 0.15, h * 0.2, w * 0.85, h * 0.8),
            line(&[(w * 0.15, h * 0.2), (c.0, c.1), (w * 0.85, h * 0.2)]),
            line(&[(w * 0.15, h * 0.8), (c.0, c.1), (w * 0.85, h * 0.8)]),
        ],
        "valvula-reguladora" => {
            let mut v = body();
            v.extend(diaphragm(w, h));
            v.push(line(&[
                (c.0 + w * 0.2, h * 0.12),
                (w * 0.95, h * 0.12),
                (w * 0.95, c.1),
            ]));
            v
        }
        "esdv" | "valvula-purga" => {
            let mut v = body();
            v.extend(stem_box(w, h, false));
            if key == "valvula-purga" {
                v.push(dot(c, h * 0.08));
            }
            v
        }
        _ => return None,
    })
}
