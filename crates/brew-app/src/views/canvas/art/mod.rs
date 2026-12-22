//! Dibujos del banco de símbolos (\`brew_core::drawing::library\`), por clave, dentro de un marco
//! de \`w\` × \`h\` px. Siguen ISO 10628-2 (equipos y accesorios), ISA-5.1 (instrumentos) e
//! IEC 60617 (eléctrico), con los mismos trazos que \`symbols.rs\`. El texto del símbolo
//! (letras ISA, «M», «FC») lo pone quien lo muestra, centrado.

mod electrical;
mod equipment;
mod instruments;
mod notes;
mod packaging;
mod piping;
mod process;
mod valves;

use super::symbols::{Mark, Pt, circle, closed, open};

pub(super) fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Mark {
    closed(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

pub(super) fn line(pts: &[Pt]) -> Mark {
    open(pts.to_vec())
}

pub(super) fn dot(c: Pt, r: f32) -> Mark {
    circle(c, r)
}

/// El dibujo del símbolo \`key\`; una caja si la clave no tiene dibujo propio.
pub fn art(key: &str, w: f32, h: f32) -> Vec<Mark> {
    let found = valves::art(key, w, h)
        .or_else(|| equipment::art(key, w, h))
        .or_else(|| process::exchangers(key, w, h))
        .or_else(|| process::others(key, w, h))
        .or_else(|| piping::art(key, w, h))
        .or_else(|| instruments::art(key, w, h))
        .or_else(|| electrical::art(key, w, h))
        .or_else(|| notes::art(key, w, h))
        .or_else(|| packaging::art(key, w, h));
    found.unwrap_or_else(|| vec![rect(0.0, 0.0, w, h)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use brew_core::drawing::library::SYMBOLS;

    #[test]
    fn every_bank_symbol_has_its_drawing_inside_the_frame() {
        for s in &SYMBOLS {
            let probe = [
                valves::art(s.key, 1.0, 1.0),
                equipment::art(s.key, 1.0, 1.0),
                process::exchangers(s.key, 1.0, 1.0),
                process::others(s.key, 1.0, 1.0),
                piping::art(s.key, 1.0, 1.0),
                instruments::art(s.key, 1.0, 1.0),
                electrical::art(s.key, 1.0, 1.0),
                notes::art(s.key, 1.0, 1.0),
                packaging::art(s.key, 1.0, 1.0),
            ];
            assert!(probe.iter().any(Option::is_some), "sin dibujo: {}", s.key);
            for m in art(s.key, 90.0, 60.0) {
                for (x, y) in &m.pts {
                    assert!(
                        (-0.6..=90.6).contains(x) && (-0.6..=60.6).contains(y),
                        "{} {x} {y}",
                        s.key
                    );
                }
            }
        }
    }
}
