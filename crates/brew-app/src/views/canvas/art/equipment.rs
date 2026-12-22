//! Bombas, compresores y recipientes (ISO 10628-2).

use super::super::symbols::{Head, Mark, arc, circle, closed, open, pump, vessel, zigzag};
use super::{line, rect};
use std::f32::consts::PI;

/// Bomba o compresor: círculo con algo adentro.
fn round(w: f32, h: f32, inner: Vec<Mark>) -> Vec<Mark> {
    let c = (w / 2.0, h / 2.0);
    let r = w.min(h) * 0.4;
    let mut v = vec![
        line(&[(0.0, c.1), (c.0 - r, c.1)]),
        line(&[(c.0 + r, c.1), (w, c.1)]),
        circle(c, r),
    ];
    v.extend(inner);
    v
}

fn pumps(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    let r = w.min(h) * 0.4;
    Some(match key {
        "bomba-centrifuga" => pump(w, h),
        "bomba-dp" => round(
            w,
            h,
            vec![
                line(&[
                    (c.0 - r * 0.5, c.1 - r * 0.5),
                    (c.0 + r * 0.5, c.1 + r * 0.5),
                ]),
                line(&[
                    (c.0 - r * 0.5, c.1 + r * 0.5),
                    (c.0 + r * 0.5, c.1 - r * 0.5),
                ]),
            ],
        ),
        "bomba-vacio" => round(
            w,
            h,
            vec![line(&[
                (c.0 - r * 0.5, c.1 - r * 0.3),
                (c.0, c.1 + r * 0.4),
                (c.0 + r * 0.5, c.1 - r * 0.3),
            ])],
        ),
        "bomba-diafragma" => round(
            w,
            h,
            vec![open(arc(c, (r * 0.6, r * 0.4), 0.0, PI).collect())],
        ),
        "bomba-engranes" => round(
            w,
            h,
            vec![
                circle((c.0 - r * 0.3, c.1), r * 0.3),
                circle((c.0 + r * 0.3, c.1), r * 0.3),
            ],
        ),
        "bomba-tornillo" | "compresor-tornillo" => round(
            w,
            h,
            vec![zigzag(c.0 - r * 0.6, c.0 + r * 0.6, c.1, r * 0.3, 8)],
        ),
        "bomba-sumergible" => vec![
            line(&[(0.0, h * 0.15), (w, h * 0.15)]),
            line(&[(c.0, 0.0), (c.0, h * 0.35)]),
            rect(w * 0.3, h * 0.35, w * 0.7, h * 0.9),
            line(&[(w * 0.3, h * 0.6), (w * 0.7, h * 0.6)]),
        ],
        "bomba-turbina-vertical" => vec![
            rect(w * 0.3, 0.0, w * 0.7, h * 0.2),
            line(&[(c.0, h * 0.2), (c.0, h)]),
            line(&[(c.0, h * 0.35), (w, h * 0.35)]),
            rect(w * 0.35, h * 0.6, w * 0.65, h * 0.95),
        ],
        "compresor-centrifugo" | "soplador" => {
            let mut v = round(
                w,
                h,
                vec![closed(vec![
                    (c.0 - r * 0.4, c.1 - r * 0.4),
                    (c.0 + r * 0.5, c.1),
                    (c.0 - r * 0.4, c.1 + r * 0.4),
                ])],
            );
            if key == "compresor-centrifugo" {
                v.push(line(&[
                    (c.0 - r * 0.8, c.1 - r * 0.6),
                    (c.0 + r * 0.8, c.1 - r * 0.2),
                ]));
            }
            v
        }
        "ventilador" => vec![
            circle(c, r),
            line(&[(c.0, c.1 - r), (w, c.1 - r)]),
            line(&[(c.0 - r, c.1 + r), (c.0 + r, c.1 + r)]),
        ],
        "compresor-reciprocante" => vec![
            line(&[(0.0, c.1), (w * 0.25, c.1)]),
            line(&[(w * 0.75, c.1), (w, c.1)]),
            rect(w * 0.25, h * 0.25, w * 0.75, h * 0.75),
            closed(vec![
                (w * 0.4, h * 0.35),
                (w * 0.6, c.1),
                (w * 0.4, h * 0.65),
            ]),
        ],
        _ => return None,
    })
}

fn vessels(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    let nozzle = |y: f32| line(&[(0.0, y), (w * 0.15, y)]);
    let tall = |w: f32, h: f32| vessel(w * 0.6, h, Head::Dished, Head::Dished);
    let shift = |mut v: Vec<Mark>, dx: f32| {
        for m in &mut v {
            for p in &mut m.pts {
                p.0 += dx;
            }
        }
        v
    };
    Some(match key {
        "tanque-abierto" => vec![open(vec![
            (w * 0.1, 0.0),
            (w * 0.1, h),
            (w * 0.9, h),
            (w * 0.9, 0.0),
        ])],
        "recipiente-presion" | "tambor-vertical" | "olla" => vessel(
            w,
            h,
            Head::Dished,
            if key == "olla" {
                Head::Flat
            } else {
                Head::Dished
            },
        ),
        "columna" | "columna-empacada" => {
            let mut v = shift(tall(w, h), w * 0.2);
            if key == "columna-empacada" {
                v.push(line(&[(w * 0.2, h * 0.3), (w * 0.8, h * 0.7)]));
                v.push(line(&[(w * 0.2, h * 0.7), (w * 0.8, h * 0.3)]));
            } else {
                v.extend((1..5).map(|k| {
                    line(&[
                        (w * 0.2, h * k as f32 / 5.0),
                        (w * 0.65, h * k as f32 / 5.0),
                    ])
                }));
            }
            v
        }
        "reactor-agitado" => {
            let mut v = vessel(w, h, Head::Dished, Head::Dished);
            v.push(line(&[(c.0, 0.0), (c.0, h * 0.75)]));
            v.push(line(&[
                (c.0 - w * 0.2, h * 0.75),
                (c.0 + w * 0.2, h * 0.75),
            ]));
            v
        }
        "tambor-horizontal" | "separador-trifasico" => {
            let r = h * 0.5;
            let mut pts: Vec<_> = arc((r, c.1), (r, r), PI / 2.0, 1.5 * PI).collect();
            pts.extend(arc((w - r, c.1), (r, r), -PI / 2.0, PI / 2.0));
            let mut v = vec![closed(pts)];
            if key == "separador-trifasico" {
                v.push(line(&[(w * 0.4, 0.0), (w * 0.4, h)]));
                v.push(line(&[(w * 0.65, 0.0), (w * 0.65, h)]));
            }
            v
        }
        "tanque-esferico" => {
            let r = w.min(h) * 0.4;
            vec![
                circle((c.0, r), r),
                line(&[(c.0 - r * 0.7, r * 1.7), (c.0 - r, h)]),
                line(&[(c.0 + r * 0.7, r * 1.7), (c.0 + r, h)]),
            ]
        }
        "recipiente-enchaquetado" | "fermentador" => {
            let mut v = vessel(w, h, Head::Dished, Head::Cone);
            v.push(line(&[(w * 0.08, h * 0.25), (w * 0.08, h * 0.6)]));
            v.push(line(&[(w * 0.92, h * 0.25), (w * 0.92, h * 0.6)]));
            v
        }
        "tanque-madurado" => vessel(w, h, Head::Dished, Head::Dished),
        "tanque-almacenamiento" => vec![
            rect(0.0, h * 0.1, w, h),
            line(&[(0.0, h * 0.1), (w, h * 0.1)]),
        ],
        "tanque-techo-flotante" => vec![
            open(vec![(0.0, 0.0), (0.0, h), (w, h), (w, 0.0)]),
            line(&[(0.0, h * 0.25), (w, h * 0.25)]),
            nozzle(h * 0.8),
        ],
        "tanque-techo-conico" => vec![closed(vec![
            (0.0, h * 0.25),
            (c.0, 0.0),
            (w, h * 0.25),
            (w, h),
            (0.0, h),
        ])],
        "silo" => vec![closed(vec![
            (0.0, 0.0),
            (w, 0.0),
            (w, h * 0.65),
            (c.0 + w * 0.1, h),
            (c.0 - w * 0.1, h),
            (0.0, h * 0.65),
        ])],
        _ => return None,
    })
}

pub fn art(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    pumps(key, w, h).or_else(|| vessels(key, w, h))
}
