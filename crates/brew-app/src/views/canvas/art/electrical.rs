//! Eléctrico (IEC 60617): acometida, tablero, interruptor, diferencial, fusible, contactor,
//! relé de estado sólido, arrancador, transformador, fuente, tierra y paro de emergencia.

use super::super::symbols::{Mark, circle, closed};
use super::{line, rect};

pub fn art(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    let r = w.min(h) * 0.4;
    // Polo de maniobra: entrada arriba, contacto inclinado, salida abajo.
    let pole = |mark: Vec<Mark>| {
        let mut v = vec![
            line(&[(c.0, 0.0), (c.0, h * 0.3)]),
            line(&[(c.0, h * 0.3), (c.0 - w * 0.25, h * 0.65)]),
            line(&[(c.0, h * 0.7), (c.0, h)]),
        ];
        v.extend(mark);
        v
    };
    Some(match key {
        "acometida" => vec![circle(c, r), line(&[(c.0, c.1 + r), (c.0, h)])],
        "tablero" => vec![rect(0.0, 0.0, w, h), line(&[(0.0, h * 0.2), (w, h * 0.2)])],
        "interruptor" => pole(vec![closed(vec![
            (c.0 - w * 0.08, h * 0.25),
            (c.0 + w * 0.08, h * 0.25),
            (c.0 + w * 0.08, h * 0.35),
            (c.0 - w * 0.08, h * 0.35),
        ])]),
        "diferencial" => pole(vec![circle((c.0 + w * 0.25, c.1), w.min(h) * 0.1)]),
        "fusible" => vec![
            line(&[(c.0, 0.0), (c.0, h)]),
            rect(c.0 - w * 0.2, h * 0.25, c.0 + w * 0.2, h * 0.75),
        ],
        "contactor" | "arrancador" => {
            let mut v = pole(vec![]);
            v.push(circle((c.0, h * 0.3), w.min(h) * 0.05));
            if key == "arrancador" {
                v.push(rect(c.0 + w * 0.05, h * 0.75, c.0 + w * 0.4, h * 0.95));
            }
            v
        }
        "ssr" => vec![
            rect(w * 0.1, h * 0.1, w * 0.9, h * 0.9),
            closed(vec![
                (w * 0.3, h * 0.3),
                (w * 0.55, c.1),
                (w * 0.3, h * 0.7),
            ]),
            line(&[(w * 0.55, h * 0.3), (w * 0.55, h * 0.7)]),
        ],
        "transformador" => vec![
            circle((c.0, h * 0.35), r * 0.6),
            circle((c.0, h * 0.65), r * 0.6),
        ],
        "fuente-24v" => vec![
            rect(w * 0.05, h * 0.1, w * 0.95, h * 0.9),
            line(&[(w * 0.05, h * 0.9), (w * 0.95, h * 0.1)]),
        ],
        "tierra" => vec![
            line(&[(c.0, 0.0), (c.0, h * 0.5)]),
            line(&[(c.0 - w * 0.35, h * 0.5), (c.0 + w * 0.35, h * 0.5)]),
            line(&[(c.0 - w * 0.22, h * 0.68), (c.0 + w * 0.22, h * 0.68)]),
            line(&[(c.0 - w * 0.1, h * 0.86), (c.0 + w * 0.1, h * 0.86)]),
        ],
        "paro-emergencia" => vec![
            circle(c, r),
            circle(c, r * 0.55),
            line(&[(c.0, c.1 + r), (c.0, h)]),
        ],
        _ => return None,
    })
}
