//! Giro y espejo del dibujo de un símbolo: lo que `orient` hace con los puertos, punto a punto.

type Pt = (f32, f32);

/// Un punto del dibujo sin girar (`w0` × `h0`) en el marco girado: primero el espejo
/// horizontal y luego `quarters` cuartos de vuelta en el sentido de las agujas del reloj.
pub fn turn((x, y): Pt, (w0, h0): Pt, quarters: u16, mirrored: bool) -> Pt {
    let x = if mirrored { w0 - x } else { x };
    match quarters {
        1 => (h0 - y, x),
        2 => (w0 - x, h0 - y),
        3 => (y, w0 - x),
        _ => (x, y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_keeps_the_symbol_in_its_frame() {
        // Sin girar, la salida (x = 80) queda a la derecha; girado 90°, abajo; espejado, a la
        // izquierda.
        assert_eq!(turn((80.0, 60.0), (80.0, 120.0), 1, false), (60.0, 80.0));
        assert_eq!(turn((80.0, 60.0), (80.0, 120.0), 0, true), (0.0, 60.0));
        assert_eq!(turn((0.0, 0.0), (80.0, 120.0), 2, false), (80.0, 120.0));
        assert_eq!(turn((0.0, 0.0), (80.0, 120.0), 3, false), (0.0, 80.0));
    }
}
