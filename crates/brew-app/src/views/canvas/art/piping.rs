//! Accesorios de tubería (ISO 10628-2): todos con la línea que los atraviesa por la mitad.

use super::super::symbols::{Mark, arc, circle, closed, open, zigzag};
use super::{dot, line, rect};
use std::f32::consts::PI;

pub fn art(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    let run = |x0: f32, x1: f32| vec![line(&[(0.0, c.1), (x0, c.1)]), line(&[(x1, c.1), (w, c.1)])];
    let with = |x0: f32, x1: f32, mut extra: Vec<Mark>| {
        let mut v = run(x0, x1);
        v.append(&mut extra);
        v
    };
    Some(match key {
        "par-bridas" => with(
            c.0 - w * 0.05,
            c.0 + w * 0.05,
            vec![
                line(&[(c.0 - w * 0.05, h * 0.2), (c.0 - w * 0.05, h * 0.8)]),
                line(&[(c.0 + w * 0.05, h * 0.2), (c.0 + w * 0.05, h * 0.8)]),
            ],
        ),
        "reductor" => with(
            w * 0.3,
            w * 0.7,
            vec![closed(vec![
                (w * 0.3, h * 0.2),
                (w * 0.7, h * 0.35),
                (w * 0.7, h * 0.65),
                (w * 0.3, h * 0.8),
            ])],
        ),
        "reductor-excentrico" => with(
            w * 0.3,
            w * 0.7,
            vec![closed(vec![
                (w * 0.3, h * 0.2),
                (w * 0.7, h * 0.2),
                (w * 0.7, h * 0.6),
                (w * 0.3, h * 0.8),
            ])],
        ),
        "filtro-y" => with(
            c.0 - w * 0.15,
            c.0 + w * 0.15,
            vec![
                closed(vec![
                    (c.0 - w * 0.15, h * 0.3),
                    (c.0 + w * 0.15, c.1),
                    (c.0 - w * 0.15, h * 0.7),
                ]),
                line(&[(c.0, c.1), (c.0 + w * 0.1, h * 0.9)]),
            ],
        ),
        "filtro-canasta" => with(
            w * 0.3,
            w * 0.7,
            vec![
                rect(w * 0.3, h * 0.15, w * 0.7, h * 0.85),
                rect(w * 0.38, h * 0.3, w * 0.62, h * 0.75),
            ],
        ),
        "placa-orificio" => with(
            c.0,
            c.0,
            vec![
                line(&[(c.0, h * 0.15), (c.0, h * 0.85)]),
                line(&[(c.0 - w * 0.05, h * 0.25), (c.0 - w * 0.05, h * 0.75)]),
            ],
        ),
        "trampa-vapor" => with(
            c.0 - h * 0.3,
            c.0 + h * 0.3,
            vec![
                circle(c, h * 0.3),
                dot(c, h * 0.06),
                line(&[(c.0, c.1 - h * 0.3), (c.0, c.1 + h * 0.3)]),
            ],
        ),
        "brida-ciega" => vec![
            line(&[(0.0, c.1), (c.0, c.1)]),
            rect(c.0, h * 0.2, c.0 + w * 0.06, h * 0.8),
        ],
        "disco-ruptura" => with(
            c.0,
            c.0,
            vec![
                open(
                    arc(
                        (c.0 - w * 0.08, c.1),
                        (w * 0.1, h * 0.3),
                        -PI / 2.0,
                        PI / 2.0,
                    )
                    .collect(),
                ),
                line(&[(c.0, h * 0.2), (c.0, h * 0.8)]),
            ],
        ),
        "junta-expansion" => with(
            w * 0.25,
            w * 0.75,
            vec![
                line(&[(w * 0.25, h * 0.2), (w * 0.25, h * 0.8)]),
                line(&[(w * 0.75, h * 0.2), (w * 0.75, h * 0.8)]),
                zigzag(w * 0.25, w * 0.75, c.1, h * 0.25, 12),
            ],
        ),
        "figura-8" => vec![
            line(&[(0.0, c.1), (c.0 - h * 0.25, c.1)]),
            circle((c.0 - h * 0.12, c.1), h * 0.12),
            closed(
                super::super::symbols::arc(
                    (c.0 + h * 0.15, c.1),
                    (h * 0.12, h * 0.12),
                    0.0,
                    2.0 * PI,
                )
                .collect(),
            ),
            line(&[(c.0 + h * 0.27, c.1), (w, c.1)]),
        ],
        "desobrecalentador" => with(
            w * 0.3,
            w * 0.7,
            vec![rect(w * 0.3, h * 0.25, w * 0.7, h * 0.75)],
        ),
        "manguera" => vec![
            line(&[(0.0, c.1), (w * 0.15, c.1)]),
            zigzag(w * 0.15, w * 0.85, c.1, h * 0.18, 8),
            line(&[(w * 0.85, c.1), (w, c.1)]),
        ],
        "conexion-muestreo" => vec![
            line(&[(c.0, h), (c.0, h * 0.45)]),
            closed(vec![
                (c.0 - w * 0.12, h * 0.2),
                (c.0, h * 0.45),
                (c.0 + w * 0.12, h * 0.2),
            ]),
            line(&[(c.0, h * 0.2), (c.0, 0.0)]),
        ],
        "tapon-cap" => vec![
            line(&[(0.0, c.1), (c.0, c.1)]),
            open(arc((c.0, c.1), (w * 0.1, h * 0.3), -PI / 2.0, PI / 2.0).collect()),
        ],
        "tapon-plug" => vec![
            line(&[(0.0, c.1), (c.0, c.1)]),
            rect(c.0, h * 0.3, c.0 + w * 0.12, h * 0.7),
        ],
        "silenciador-venteo" => {
            let mut v = vec![
                rect(w * 0.2, 0.0, w * 0.8, h * 0.75),
                line(&[(c.0, h * 0.75), (c.0, h)]),
            ];
            v.extend((1..5).map(|k| {
                line(&[
                    (w * 0.2, h * 0.15 * k as f32),
                    (w * 0.8, h * 0.15 * k as f32),
                ])
            }));
            v
        }
        "embudo-drenaje" => vec![
            open(vec![(w * 0.1, 0.0), (c.0, h * 0.5), (w * 0.9, 0.0)]),
            line(&[(c.0, h * 0.5), (c.0, h)]),
        ],
        _ => return None,
    })
}
