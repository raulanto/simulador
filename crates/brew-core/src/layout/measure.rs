use crate::equipment::Equipment;
use crate::id::ElementId;
use crate::project::Project;
use crate::units::PositionMm;

/// Distancia entre dos puntos, en mm.
pub fn distance(a: PositionMm, b: PositionMm) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn center(e: &Equipment) -> PositionMm {
    PositionMm {
        x: e.position.x + e.size.width / 2.0,
        y: e.position.y + e.size.height / 2.0,
    }
}

/// Hueco libre entre los contornos de dos equipos; 0 si se tocan o se enciman.
fn gap(a: &Equipment, b: &Equipment) -> f64 {
    let axis = |a0: f64, a1: f64, b0: f64, b1: f64| (b0 - a1).max(a0 - b1).max(0.0);
    let dx = axis(
        a.position.x,
        a.position.x + a.size.width,
        b.position.x,
        b.position.x + b.size.width,
    );
    let dy = axis(
        a.position.y,
        a.position.y + a.size.height,
        b.position.y,
        b.position.y + b.size.height,
    );
    dx.hypot(dy)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measurement {
    /// Entre centros, en mm.
    pub center_mm: f64,
    /// Entre contornos, en mm.
    pub gap_mm: f64,
}

/// Mide entre dos equipos del proyecto.
pub fn measure(project: &Project, a: &ElementId, b: &ElementId) -> Option<Measurement> {
    let (a, b) = (project.equipment(a)?, project.equipment(b)?);
    Some(Measurement {
        center_mm: distance(center(a), center(b)),
        gap_mm: gap(a, b),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::project;

    #[test]
    fn measures_between_centers_and_contours() {
        let mut p = project();
        // Ollas de 400 × 500 mm separadas 1000 mm en x: hueco de 600 mm.
        p.equipment[1].position = PositionMm { x: 1000.0, y: 0.0 };
        let m = measure(&p, &p.equipment[0].id, &p.equipment[1].id);
        assert_eq!(
            m,
            Some(Measurement {
                center_mm: 1000.0,
                gap_mm: 600.0
            })
        );
        assert_eq!(measure(&p, &p.equipment[0].id, &ElementId::new("x")), None);
        assert_eq!(
            distance(PositionMm { x: 0.0, y: 0.0 }, PositionMm { x: 3.0, y: 4.0 }),
            5.0
        );
    }
}
