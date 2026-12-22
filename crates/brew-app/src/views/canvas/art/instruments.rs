//! Instrumentos (ISA-5.1): burbuja de campo, de panel (línea), de DCS (en cuadro), funciones de
//! computadora y PLC, y los locales (rotámetro, manómetro, mirilla). Elementos de caudal: la
//! caja en la línea con sus letras, Venturi, Pitot, termopozo y sello.

use super::super::symbols::{Mark, circle, closed, open};
use super::{line, rect};

fn bubble(w: f32, h: f32) -> Vec<Mark> {
    let c = (w / 2.0, h / 2.0);
    vec![circle(c, w.min(h) * 0.42)]
}

pub fn art(key: &str, w: f32, h: f32) -> Option<Vec<Mark>> {
    let c = (w / 2.0, h / 2.0);
    let r = w.min(h) * 0.42;
    let inline = |inner: Vec<Mark>| {
        let mut v = vec![line(&[(0.0, c.1), (w, c.1)])];
        v.extend(inner);
        v
    };
    Some(match key {
        "ti" | "tt" | "pi" | "pt" | "fi" | "ft" | "li" | "lt" | "psh" | "lsh" | "lsl" | "ai"
        | "tsh" | "tsl" | "fsh" | "isa-campo" => bubble(w, h),
        "tic" | "pic" | "fic" | "lic" | "aic" | "isa-panel" => {
            let mut v = bubble(w, h);
            v.push(line(&[(c.0 - r, c.1), (c.0 + r, c.1)]));
            v
        }
        "isa-dcs" | "display-compartido" => {
            let mut v = vec![rect(c.0 - r, c.1 - r, c.0 + r, c.1 + r)];
            v.extend(bubble(w, h));
            if key == "display-compartido" {
                v.push(line(&[(c.0 - r, c.1), (c.0 + r, c.1)]));
            }
            v
        }
        "funcion-computadora" => vec![closed(vec![
            (c.0 - r, c.1),
            (c.0 - r * 0.5, c.1 - r),
            (c.0 + r * 0.5, c.1 - r),
            (c.0 + r, c.1),
            (c.0 + r * 0.5, c.1 + r),
            (c.0 - r * 0.5, c.1 + r),
        ])],
        "plc" => vec![
            rect(c.0 - r, c.1 - r, c.0 + r, c.1 + r),
            closed(vec![
                (c.0, c.1 - r),
                (c.0 + r, c.1),
                (c.0, c.1 + r),
                (c.0 - r, c.1),
            ]),
        ],
        "enclavamiento" => vec![closed(vec![
            (c.0, c.1 - r),
            (c.0 + r, c.1),
            (c.0, c.1 + r),
            (c.0 - r, c.1),
        ])],
        "rotametro" => vec![
            closed(vec![
                (c.0 - w * 0.1, 0.0),
                (c.0 + w * 0.1, 0.0),
                (c.0 + w * 0.05, h),
                (c.0 - w * 0.05, h),
            ]),
            line(&[(c.0 - w * 0.06, h * 0.55), (c.0 + w * 0.06, h * 0.55)]),
        ],
        "manometro" => vec![
            circle((c.0, c.1 * 0.8), r * 0.8),
            line(&[(c.0, c.1 * 0.8), (c.0 + r * 0.5, c.1 * 0.8 - r * 0.5)]),
            line(&[(c.0, c.1 * 0.8 + r * 0.8), (c.0, h)]),
        ],
        "mirilla-nivel" => vec![
            rect(c.0 - w * 0.12, 0.0, c.0 + w * 0.12, h),
            line(&[(c.0 - w * 0.12, c.1), (c.0 + w * 0.12, c.1)]),
        ],
        "electromagnetico" | "turbina" | "vortice" | "coriolis" | "ultrasonico" => {
            inline(vec![rect(
                c.0 - w * 0.22,
                h * 0.25,
                c.0 + w * 0.22,
                h * 0.75,
            )])
        }
        "venturi" => vec![
            open(vec![
                (0.0, h * 0.25),
                (c.0 - w * 0.1, h * 0.4),
                (c.0 + w * 0.1, h * 0.4),
                (w, h * 0.25),
            ]),
            open(vec![
                (0.0, h * 0.75),
                (c.0 - w * 0.1, h * 0.6),
                (c.0 + w * 0.1, h * 0.6),
                (w, h * 0.75),
            ]),
        ],
        "pitot" => inline(vec![
            line(&[(c.0, 0.0), (c.0, c.1)]),
            line(&[(c.0, c.1), (c.0 - w * 0.12, c.1)]),
        ]),
        "termopozo" => vec![open(vec![
            (c.0 - w * 0.08, 0.0),
            (c.0 - w * 0.08, h * 0.8),
            (c.0, h),
            (c.0 + w * 0.08, h * 0.8),
            (c.0 + w * 0.08, 0.0),
        ])],
        "sello-diafragma" => vec![
            line(&[(c.0, 0.0), (c.0, h * 0.4)]),
            rect(c.0 - w * 0.15, h * 0.4, c.0 + w * 0.15, h * 0.55),
            line(&[(c.0 - w * 0.2, h * 0.65), (c.0 + w * 0.2, h * 0.65)]),
        ],
        _ => return None,
    })
}
