//! Único punto de conversión entre mm del dominio y píxeles/unidades del canvas.
//! El canvas de Ely trabaja en unidades; aquí 1 unidad = 1 mm, y el zoom da píxeles por mm.

use brew_core::PositionMm;
use gpui::{Pixels, Point};

/// mm por unidad del canvas.
pub const MM_PER_UNIT: f64 = 1.0;

pub fn to_canvas(p: PositionMm) -> (f32, f32) {
    ((p.x / MM_PER_UNIT) as f32, (p.y / MM_PER_UNIT) as f32)
}

pub fn to_mm((x, y): (f32, f32)) -> PositionMm {
    PositionMm {
        x: f64::from(x) * MM_PER_UNIT,
        y: f64::from(y) * MM_PER_UNIT,
    }
}

/// Una longitud del dominio en unidades del canvas.
pub fn len(mm: f64) -> f32 {
    (mm / MM_PER_UNIT) as f32
}

/// Un desplazamiento en píxeles de pantalla, en mm, al zoom dado.
pub fn px_to_mm(px: f32, zoom: f32) -> f64 {
    f64::from(px / zoom) * MM_PER_UNIT
}

/// mm que cubre un píxel, para mostrar la escala.
pub fn mm_per_px(zoom: f32) -> f64 {
    MM_PER_UNIT / f64::from(zoom)
}

pub fn xy(p: Point<Pixels>) -> (f32, f32) {
    (f32::from(p.x), f32::from(p.y))
}

/// `850 mm` o `1,25 m`, como se lee en planta.
pub fn format_length(mm: f64) -> String {
    if mm.abs() >= 1000.0 {
        format!("{:.2} m", mm / 1000.0).replace('.', ",")
    } else {
        format!("{mm:.0} mm")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_format() {
        let p = PositionMm {
            x: 1250.0,
            y: -50.0,
        };
        assert_eq!(to_mm(to_canvas(p)), p);
        assert_eq!(format_length(850.0), "850 mm");
        assert_eq!(format_length(1250.0), "1,25 m");
        assert_eq!(px_to_mm(10.0, 0.5), 20.0);
    }
}
