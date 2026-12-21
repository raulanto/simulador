//! Áreas del plano según el modelo físico ISA-88 (sitio › área › celda de proceso › unidad).
//! Un área es un polígono en mm; un equipo pertenece al área más pequeña que contiene su centro,
//! así que moverlo lo cambia de área sin guardar nada aparte.

use serde::{Deserialize, Serialize};

use crate::equipment::Equipment;
use crate::id::ElementId;
use crate::project::Project;
use crate::style::Color;
use crate::units::PositionMm;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AreaLevel {
    Site,
    #[default]
    Area,
    ProcessCell,
    Unit,
}

impl AreaLevel {
    pub const ALL: [Self; 4] = [Self::Site, Self::Area, Self::ProcessCell, Self::Unit];

    pub fn label(self) -> &'static str {
        match self {
            Self::Site => "Sitio",
            Self::Area => "Área",
            Self::ProcessCell => "Celda de proceso",
            Self::Unit => "Unidad",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub id: ElementId,
    /// Código corto que va en la etiqueta del plano: `100`, `200`, `A1`.
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub level: AreaLevel,
    /// Área que la contiene en la jerarquía ISA-88.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<ElementId>,
    /// Borde y fondo tenue; sin color, el del tema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// Vértices del polígono en mm (4 para un rectángulo).
    pub points: Vec<PositionMm>,
    /// Inicio de la serie de tags: área 100 → TK-101, P-102. 0: sin numeración por área.
    #[serde(default)]
    pub series: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Bloqueada: sus equipos no se mueven ni se borran.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
}

impl Area {
    /// Un área rectangular de `a` a `b`.
    pub fn rect(id: ElementId, code: &str, name: &str, a: PositionMm, b: PositionMm) -> Self {
        let (x0, x1) = (a.x.min(b.x), a.x.max(b.x));
        let (y0, y1) = (a.y.min(b.y), a.y.max(b.y));
        Self {
            id,
            code: code.into(),
            name: name.into(),
            level: AreaLevel::Area,
            parent: None,
            color: None,
            points: [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                .map(|(x, y)| PositionMm { x, y })
                .to_vec(),
            series: code.parse().unwrap_or(0),
            hidden: false,
            locked: false,
        }
    }

    /// `100 – Cocimiento`.
    pub fn title(&self) -> String {
        format!("{} – {}", self.code, self.name)
    }

    /// Punto dentro del polígono (regla par-impar).
    pub fn contains(&self, p: PositionMm) -> bool {
        let n = self.points.len();
        let mut inside = false;
        for i in 0..n {
            let (a, b) = (self.points[i], self.points[(i + n - 1) % n]);
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
        inside
    }

    /// Superficie en m².
    pub fn area_m2(&self) -> f64 {
        polygon_area_m2(&self.points)
    }

    /// Esquina superior izquierda y tamaño del rectángulo que lo encierra, en mm.
    pub fn bounds(&self) -> (PositionMm, PositionMm) {
        let xs = self.points.iter().map(|p| p.x);
        let ys = self.points.iter().map(|p| p.y);
        let min = PositionMm {
            x: xs.clone().fold(f64::INFINITY, f64::min),
            y: ys.clone().fold(f64::INFINITY, f64::min),
        };
        let max = PositionMm {
            x: xs.fold(f64::NEG_INFINITY, f64::max),
            y: ys.fold(f64::NEG_INFINITY, f64::max),
        };
        (min, max)
    }

    /// Si el número de un tag cae en la serie del área (100–199 para la 100).
    pub fn in_series(&self, number: u32) -> bool {
        self.series == 0 || (number >= self.series && number < self.series + 100)
    }
}

/// Superficie de un polígono en m² (fórmula del área de Gauss, puntos en mm).
pub fn polygon_area_m2(points: &[PositionMm]) -> f64 {
    let n = points.len();
    let twice: f64 = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    twice.abs() / 2.0 / 1e6
}

fn center(e: &Equipment) -> PositionMm {
    PositionMm {
        x: e.position.x + e.size.width / 2.0,
        y: e.position.y + e.size.height / 2.0,
    }
}

impl Project {
    /// El área más pequeña que contiene el punto.
    pub fn area_at(&self, p: PositionMm) -> Option<&Area> {
        self.drawing
            .areas
            .iter()
            .filter(|a| a.contains(p))
            .min_by(|a, b| a.area_m2().total_cmp(&b.area_m2()))
    }

    /// El área a la que pertenece un equipo (por su centro).
    pub fn area_of(&self, e: &Equipment) -> Option<&Area> {
        self.assigned_area(e).or_else(|| self.area_at(center(e)))
    }

    /// El área puesta a mano para el equipo, si la tiene (y existe).
    pub fn assigned_area(&self, e: &Equipment) -> Option<&Area> {
        let (_, a) = self.drawing.assigned.iter().find(|(id, _)| id == &e.id)?;
        self.drawing.area(a)
    }

    /// Los equipos de un área (los que la tienen como la más pequeña que los contiene).
    pub fn area_members(&self, id: &ElementId) -> Vec<&Equipment> {
        self.equipment
            .iter()
            .filter(|e| self.area_of(e).is_some_and(|a| &a.id == id))
            .collect()
    }

    /// El área cuya serie numera al equipo: la suya o, si no tiene serie, la primera madre
    /// que la tenga (una celda de proceso usa la serie de su área, ISA-88).
    pub fn series_area(&self, e: &Equipment) -> Option<&Area> {
        let mut at = self.area_of(e);
        for _ in 0..=self.drawing.areas.len() {
            match at {
                Some(a) if a.series > 0 => return Some(a),
                Some(a) => at = a.parent.as_ref().and_then(|p| self.drawing.area(p)),
                None => return None,
            }
        }
        None
    }

    /// Si un equipo está en un área bloqueada o en alguna de sus áreas madre.
    pub fn in_locked_area(&self, e: &Equipment) -> bool {
        let mut at = self.area_of(e);
        let mut hops = 0;
        while let Some(a) = at {
            if a.locked {
                return true;
            }
            hops += 1;
            at = a.parent.as_ref().and_then(|p| self.drawing.area(p));
            if hops > self.drawing.areas.len() {
                break;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, y: f64) -> PositionMm {
        PositionMm { x, y }
    }

    #[test]
    fn rect_contains_and_measures() {
        let a = Area::rect(
            ElementId::new("a"),
            "100",
            "Cocimiento",
            at(0.0, 0.0),
            at(2000.0, 1000.0),
        );
        assert!(a.contains(at(10.0, 10.0)));
        assert!(!a.contains(at(2500.0, 10.0)));
        assert!((a.area_m2() - 2.0).abs() < 1e-9);
        assert_eq!(a.series, 100);
        assert!(a.in_series(100) && a.in_series(199) && !a.in_series(201) && !a.in_series(99));
    }

    #[test]
    fn polygon_l_shape() {
        let pts = [
            at(0.0, 0.0),
            at(2000.0, 0.0),
            at(2000.0, 1000.0),
            at(1000.0, 1000.0),
            at(1000.0, 2000.0),
            at(0.0, 2000.0),
        ];
        let mut a = Area::rect(ElementId::new("a"), "1", "L", at(0.0, 0.0), at(1.0, 1.0));
        a.points = pts.to_vec();
        assert!(a.contains(at(500.0, 1500.0)));
        assert!(!a.contains(at(1500.0, 1500.0)));
        assert!((a.area_m2() - 3.0).abs() < 1e-9);
    }
}
