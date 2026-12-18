//! Cómo sigue un equipo montado (`mounted_on`) a su recipiente cuando este se mueve o cambia de
//! tamaño. Misma idea que las restricciones de un editor de diseño, con resultados exactos en mm.

use serde::{Deserialize, Serialize};

use crate::units::{PositionMm, SizeMm};

/// Cómo se ata el equipo a su recipiente en un eje.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Pin {
    /// Al borde izquierdo o superior: conserva esa distancia.
    #[default]
    Start,
    /// Al borde derecho o inferior.
    End,
    /// A los dos bordes: se estira.
    Both,
    /// Al centro.
    Center,
    /// Crece en proporción al recipiente.
    Scale,
}

impl Pin {
    pub const ALL: [Pin; 5] = [Pin::Start, Pin::End, Pin::Both, Pin::Center, Pin::Scale];

    /// Dónde queda un tramo (`at`, `len`) dentro de un padre que pasa de (`from`, `size`) a
    /// (`to`, `now`).
    pub fn follow(
        self,
        (at, len): (f64, f64),
        (from, size): (f64, f64),
        (to, now): (f64, f64),
    ) -> (f64, f64) {
        let (before, after) = (at - from, from + size - at - len);
        match self {
            Pin::Start => (to + before, len),
            Pin::End => (to + now - after - len, len),
            Pin::Both => (to + before, (now - before - after).max(0.0)),
            Pin::Center => (to + (now - size) / 2.0 + before, len),
            Pin::Scale if size > 0.0 => {
                let grown = now / size;
                (to + before * grown, len * grown)
            }
            // Un padre sin tamaño no da proporción: se comporta como `Start`.
            Pin::Scale => (to + before, len),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Constraints {
    /// Horizontal.
    pub across: Pin,
    /// Vertical.
    pub down: Pin,
}

/// Un rectángulo del plano, en mm.
pub type Frame = (PositionMm, SizeMm);

impl Constraints {
    /// Dónde queda `child` cuando su recipiente pasa de `before` a `after`.
    pub fn placed(self, child: Frame, before: Frame, after: Frame) -> Frame {
        let (x, w) = self.across.follow(
            (child.0.x, child.1.width),
            (before.0.x, before.1.width),
            (after.0.x, after.1.width),
        );
        let (y, h) = self.down.follow(
            (child.0.y, child.1.height),
            (before.0.y, before.1.height),
            (after.0.y, after.1.height),
        );
        (
            PositionMm { x, y },
            SizeMm {
                width: w,
                height: h,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(x: f64, y: f64, w: f64, h: f64) -> Frame {
        (
            PositionMm { x, y },
            SizeMm {
                width: w,
                height: h,
            },
        )
    }

    #[test]
    fn each_pin_places_the_child_exactly() {
        // Recipiente de 400 mm que pasa a 600 mm y se corre 100 mm; hijo a 50 mm del borde.
        let (before, after) = ((0.0, 400.0), (100.0, 600.0));
        let child = (50.0, 100.0);
        assert_eq!(Pin::Start.follow(child, before, after), (150.0, 100.0));
        assert_eq!(Pin::End.follow(child, before, after), (350.0, 100.0));
        assert_eq!(Pin::Both.follow(child, before, after), (150.0, 300.0));
        assert_eq!(Pin::Center.follow(child, before, after), (250.0, 100.0));
        assert_eq!(Pin::Scale.follow(child, before, after), (175.0, 150.0));
        assert_eq!(Pin::Scale.follow(child, (0.0, 0.0), after), (150.0, 100.0));
    }

    #[test]
    fn constraints_combine_both_axes() {
        let c = Constraints {
            across: Pin::Center,
            down: Pin::End,
        };
        let got = c.placed(
            frame(150.0, 500.0, 100.0, 50.0),
            frame(0.0, 0.0, 400.0, 600.0),
            frame(0.0, 0.0, 500.0, 800.0),
        );
        assert_eq!(got, frame(200.0, 700.0, 100.0, 50.0));
    }
}
