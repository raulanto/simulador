//! Intercambiadores, motores, seguridad, sólidos, varios y lo de la cervecería (ISO 10628-2).

use super::super::symbols::{
    Mark, arc, chiller, circle, closed, fan, heater, open, plate_exchanger, sparger, zigzag,
};
use super::{line, rect};
use std::f32::consts::PI;

pub fn exchangers(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    Some(match key {
        "hx-tubo-coraza" => vec![
            circle((h * 0.4, c.1), h * 0.35),
            rect(h * 0.75, h * 0.2, w, h * 0.8),
            line(&[(w * 0.6, h * 0.2), (w * 0.6, 0.0)]),
        ],
        "hx-placas" => plate_exchanger(w, h),
        "hx-aire" | "torre-enfriamiento" => vec![
            rect(0.0, h * 0.45, w, h * 0.8),
            closed(vec![
                (c.0 - w * 0.12, h * 0.45),
                (c.0, h * 0.15),
                (c.0 + w * 0.12, h * 0.45),
            ]),
            line(&[(0.0, h * 0.62), (w, h * 0.62)]),
        ],
        "hx-condensador" => vec![
            circle((h * 0.3, c.1), h * 0.25),
            rect(h * 0.55, h * 0.3, w, h * 0.7),
            line(&[(w * 0.7, c.1), (w * 0.85, c.1)]),
        ],
        "hx-kettle" => vec![
            closed(vec![
                (0.0, h * 0.4),
                (w * 0.3, h * 0.4),
                (w * 0.4, 0.0),
                (w, 0.0),
                (w, h),
                (0.0, h),
            ]),
            open(
                arc(
                    (w * 0.55, h * 0.65),
                    (w * 0.3, h * 0.15),
                    PI / 2.0,
                    1.5 * PI,
                )
                .collect(),
            ),
        ],
        "hx-doble-tubo" => vec![
            rect(w * 0.1, h * 0.15, w * 0.9, h * 0.85),
            line(&[(0.0, h * 0.35), (w * 0.8, h * 0.35)]),
            line(&[(0.0, h * 0.65), (w * 0.8, h * 0.65)]),
            open(arc((w * 0.8, c.1), (w * 0.08, h * 0.15), -PI / 2.0, PI / 2.0).collect()),
        ],
        "hx-horno" => vec![
            closed(vec![
                (w * 0.1, h),
                (w * 0.1, h * 0.35),
                (c.0, h * 0.15),
                (w * 0.9, h * 0.35),
                (w * 0.9, h),
            ]),
            zigzag(w * 0.2, w * 0.8, h * 0.55, h * 0.08, 10),
            closed(vec![
                (c.0 - w * 0.08, h * 0.95),
                (c.0, h * 0.75),
                (c.0 + w * 0.08, h * 0.95),
            ]),
        ],
        _ => return None,
    })
}

pub fn others(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    let r = w.min(h) * 0.4;
    Some(match key {
        "motor-electrico" | "motor-diesel" | "variador" => vec![
            if key == "motor-electrico" {
                circle(c, r)
            } else {
                rect(w * 0.15, h * 0.15, w * 0.85, h * 0.85)
            },
            line(&[(0.0, c.1), (w * 0.1, c.1)]),
            line(&[(w * 0.9, c.1), (w, c.1)]),
        ],
        "turbina-vapor" => vec![closed(vec![
            (w * 0.1, h * 0.3),
            (w * 0.9, h * 0.1),
            (w * 0.9, h * 0.9),
            (w * 0.1, h * 0.7),
        ])],
        "arrestallamas" => {
            let mut v = vec![
                rect(w * 0.25, h * 0.2, w * 0.75, h * 0.8),
                line(&[(0.0, c.1), (w * 0.25, c.1)]),
                line(&[(w * 0.75, c.1), (w, c.1)]),
            ];
            v.extend((1..5).map(|k| {
                line(&[
                    (w * (0.25 + 0.1 * k as f32), h * 0.2),
                    (w * (0.25 + 0.1 * k as f32), h * 0.8),
                ])
            }));
            v
        }
        "banda" => vec![
            circle((h * 0.3, c.1), h * 0.25),
            circle((w - h * 0.3, c.1), h * 0.25),
            line(&[(h * 0.3, h * 0.25), (w - h * 0.3, h * 0.25)]),
            line(&[(h * 0.3, h * 0.75), (w - h * 0.3, h * 0.75)]),
        ],
        "tornillo-transportador" => vec![
            rect(0.0, h * 0.2, w, h * 0.8),
            zigzag(w * 0.05, w * 0.95, c.1, h * 0.25, 16),
        ],
        "tolva" => vec![closed(vec![
            (0.0, 0.0),
            (w, 0.0),
            (c.0 + w * 0.12, h),
            (c.0 - w * 0.12, h),
        ])],
        "ciclon" => vec![
            closed(vec![
                (w * 0.2, 0.0),
                (w * 0.8, 0.0),
                (w * 0.8, h * 0.4),
                (c.0 + w * 0.06, h),
                (c.0 - w * 0.06, h),
                (w * 0.2, h * 0.4),
            ]),
            line(&[(c.0, 0.0), (c.0, h * 0.3)]),
        ],
        "filtro-mangas" => {
            let mut v = vec![closed(vec![
                (0.0, 0.0),
                (w, 0.0),
                (w, h * 0.7),
                (c.0, h),
                (0.0, h * 0.7),
            ])];
            v.extend(
                (1..4)
                    .map(|k| line(&[(w * k as f32 / 4.0, h * 0.1), (w * k as f32 / 4.0, h * 0.6)])),
            );
            v
        }
        "valvula-rotatoria" => vec![
            circle(c, r),
            line(&[
                (c.0 - r * 0.7, c.1 - r * 0.7),
                (c.0 + r * 0.7, c.1 + r * 0.7),
            ]),
            line(&[
                (c.0 - r * 0.7, c.1 + r * 0.7),
                (c.0 + r * 0.7, c.1 - r * 0.7),
            ]),
        ],
        "mezclador-estatico" => vec![
            rect(0.0, h * 0.2, w, h * 0.8),
            zigzag(w * 0.05, w * 0.95, c.1, h * 0.25, 8),
        ],
        "filtro" => vec![
            rect(w * 0.15, h * 0.15, w * 0.85, h * 0.85),
            line(&[(w * 0.15, h * 0.85), (w * 0.85, h * 0.15)]),
        ],
        "eyector" => vec![closed(vec![
            (0.0, h * 0.2),
            (w * 0.45, h * 0.4),
            (w, h * 0.3),
            (w, h * 0.7),
            (w * 0.45, h * 0.6),
            (0.0, h * 0.8),
        ])],
        "mirilla" => vec![
            circle(c, r * 0.6),
            line(&[(0.0, c.1), (c.0 - r * 0.6, c.1)]),
            line(&[(c.0 + r * 0.6, c.1), (w, c.1)]),
            line(&[
                (c.0 - r * 0.4, c.1 - r * 0.4),
                (c.0 + r * 0.4, c.1 + r * 0.4),
            ]),
        ],
        "agitador" => vec![
            rect(w * 0.3, 0.0, w * 0.7, h * 0.15),
            line(&[(c.0, h * 0.15), (c.0, h * 0.9)]),
            line(&[(w * 0.1, h * 0.85), (w * 0.9, h * 0.95)]),
            line(&[(w * 0.1, h * 0.95), (w * 0.9, h * 0.85)]),
        ],
        "centrifuga" => vec![
            circle(c, r),
            circle(c, r * 0.3),
            line(&[(0.0, c.1), (c.0 - r, c.1)]),
        ],
        "quemador" => vec![
            line(&[(c.0, h), (c.0, h * 0.2)]),
            closed(vec![
                (c.0 - w * 0.2, h * 0.2),
                (c.0, 0.0),
                (c.0 + w * 0.2, h * 0.2),
            ]),
        ],
        "secador-rotatorio" => vec![
            rect(w * 0.1, h * 0.25, w * 0.9, h * 0.75),
            line(&[(w * 0.25, h * 0.15), (w * 0.25, h * 0.85)]),
            line(&[(w * 0.75, h * 0.15), (w * 0.75, h * 0.85)]),
        ],
        "resistencia" => heater(w, h),
        "extractor" => fan(w, h),
        "difusor" => sparger(w, h),
        "chiller" => chiller(w, h),
        _ => return None,
    })
}
