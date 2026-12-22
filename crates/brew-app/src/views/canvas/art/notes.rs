//! Marcas del dibujo: flecha de flujo, cambio de especificación, conectores a otra hoja,
//! marcas de aislamiento y traceado, límite de batería, empalme, venteo, drenaje y la posición
//! de falla (FC, FO, FL, que llevan su texto en una caja).

use super::super::symbols::{Mark, circle, closed, zigzag};
use super::{line, rect};

pub fn art(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    Some(match key {
        "flecha-flujo" => vec![closed(vec![
            (w * 0.1, h * 0.3),
            (w * 0.9, c.1),
            (w * 0.1, h * 0.7),
        ])],
        "cambio-especificacion" => vec![
            line(&[(0.0, c.1), (w, c.1)]),
            line(&[(c.0 - w * 0.1, h * 0.25), (c.0 + w * 0.1, h * 0.75)]),
            line(&[(c.0 - w * 0.1, h * 0.75), (c.0 + w * 0.1, h * 0.25)]),
        ],
        "conector-salida" => vec![closed(vec![
            (w * 0.1, h * 0.25),
            (w * 0.7, h * 0.25),
            (w * 0.9, c.1),
            (w * 0.7, h * 0.75),
            (w * 0.1, h * 0.75),
        ])],
        "conector-entrada" => vec![closed(vec![
            (w * 0.3, h * 0.25),
            (w * 0.9, h * 0.25),
            (w * 0.9, h * 0.75),
            (w * 0.3, h * 0.75),
            (w * 0.1, c.1),
        ])],
        "marca-aislamiento" => {
            let mut v = vec![line(&[(0.0, c.1), (w, c.1)])];
            v.extend((1..6).map(|k| {
                line(&[
                    (w * k as f32 / 6.0 - w * 0.04, h * 0.7),
                    (w * k as f32 / 6.0 + w * 0.04, h * 0.3),
                ])
            }));
            v
        }
        "marca-traceado" => vec![
            line(&[(0.0, c.1), (w, c.1)]),
            zigzag(w * 0.05, w * 0.95, h * 0.3, h * 0.12, 16),
        ],
        "limite-bateria" => (0..5)
            .map(|k| line(&[(c.0, h * k as f32 / 5.0), (c.0, h * (k as f32 + 0.6) / 5.0)]))
            .collect(),
        "punto-empalme" => vec![
            line(&[(0.0, c.1), (c.0 - h * 0.25, c.1)]),
            circle(c, h * 0.25),
            line(&[(c.0, c.1 - h * 0.15), (c.0, c.1 + h * 0.15)]),
            line(&[(c.0 - h * 0.15, c.1), (c.0 + h * 0.15, c.1)]),
        ],
        "venteo" => vec![
            line(&[(c.0, h), (c.0, h * 0.3)]),
            line(&[(c.0 - w * 0.15, h * 0.2), (c.0 + w * 0.15, h * 0.2)]),
            line(&[(c.0 - w * 0.1, h * 0.08), (c.0 + w * 0.1, h * 0.08)]),
        ],
        "punto-drenaje" => vec![
            line(&[(c.0, 0.0), (c.0, h * 0.6)]),
            closed(vec![
                (c.0 - w * 0.12, h * 0.6),
                (c.0 + w * 0.12, h * 0.6),
                (c.0, h * 0.9),
            ]),
        ],
        "falla-cierra" | "falla-abre" | "falla-mantiene" => {
            vec![rect(w * 0.1, h * 0.2, w * 0.9, h * 0.8)]
        }
        _ => return None,
    })
}
