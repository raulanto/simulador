use crate::units::{PositionMm, SizeMm};

/// Cuadrícula de ajuste del plano.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    pub step_mm: f64,
}

impl Default for Grid {
    fn default() -> Self {
        Self { step_mm: 50.0 }
    }
}

impl Grid {
    pub fn snap(&self, v: f64) -> f64 {
        if self.step_mm > 0.0 {
            // + 0.0 evita guardar -0 en el archivo.
            (v / self.step_mm).round() * self.step_mm + 0.0
        } else {
            v
        }
    }

    pub fn snap_position(&self, p: PositionMm) -> PositionMm {
        PositionMm {
            x: self.snap(p.x),
            y: self.snap(p.y),
        }
    }

    /// Ajusta el tamaño, sin bajar de un paso de la cuadrícula.
    pub fn snap_size(&self, s: SizeMm) -> SizeMm {
        let min = self.step_mm.max(1.0);
        SizeMm {
            width: self.snap(s.width).max(min),
            height: self.snap(s.height).max(min),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_to_nearest_step_and_keeps_minimum_size() {
        let g = Grid::default();
        assert_eq!(g.snap(74.0), 50.0);
        assert_eq!(g.snap(76.0), 100.0);
        assert_eq!(g.snap(-26.0), -50.0);
        let s = g.snap_size(SizeMm {
            width: 10.0,
            height: 430.0,
        });
        assert_eq!((s.width, s.height), (50.0, 450.0));
        assert_eq!(Grid { step_mm: 0.0 }.snap(12.3), 12.3);
    }
}
