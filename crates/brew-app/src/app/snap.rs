//! Ajuste a otros equipos al arrastrar: bordes y centros que quedan a menos de `tol` mm se
//! alinean exactamente, y se devuelven las líneas guía para dibujarlas.

/// Un rectángulo en mm: x, y, ancho, alto.
pub type Rect = (f64, f64, f64, f64);

/// Lo que hay que corregir al arrastre y las guías vertical y horizontal, en mm.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Snap {
    pub dx: f64,
    pub dy: f64,
    pub vertical: Option<f64>,
    pub horizontal: Option<f64>,
}

fn lines(at: f64, len: f64) -> [f64; 3] {
    [at, at + len / 2.0, at + len]
}

/// La corrección más chica que alinea alguna línea de `moving` con alguna de `others`.
fn best(moving: [f64; 3], others: impl Iterator<Item = [f64; 3]>, tol: f64) -> Option<(f64, f64)> {
    others
        .flat_map(|o| o.into_iter())
        .flat_map(|target| moving.into_iter().map(move |m| (target - m, target)))
        .filter(|(d, _)| d.abs() <= tol)
        .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
}

pub fn snap(moving: Rect, others: &[Rect], tol: f64) -> Snap {
    let x = best(
        lines(moving.0, moving.2),
        others.iter().map(|o| lines(o.0, o.2)),
        tol,
    );
    let y = best(
        lines(moving.1, moving.3),
        others.iter().map(|o| lines(o.1, o.3)),
        tol,
    );
    Snap {
        dx: x.map_or(0.0, |v| v.0),
        dy: y.map_or(0.0, |v| v.0),
        vertical: x.map(|v| v.1),
        horizontal: y.map(|v| v.1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_to_the_nearest_edge_or_center() {
        let others = [(0.0, 0.0, 400.0, 500.0)];
        // Borde izquierdo a 6 mm del derecho del otro: se pega a 400.
        let s = snap((406.0, 900.0, 100.0, 100.0), &others, 10.0);
        assert_eq!((s.dx, s.vertical), (-6.0, Some(400.0)));
        assert_eq!((s.dy, s.horizontal), (0.0, None));
        // Centro vertical a 3 mm del centro del otro (250).
        let s = snap((1000.0, 197.0, 50.0, 100.0), &others, 10.0);
        assert_eq!((s.dy, s.horizontal), (3.0, Some(250.0)));
        // Lejos de todo: nada.
        assert_eq!(
            snap((2000.0, 2000.0, 10.0, 10.0), &others, 10.0),
            Snap::default()
        );
    }
}
