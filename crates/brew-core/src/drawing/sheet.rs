//! Hoja normalizada: tamaño ISO 216 con orientación, marco y zonas de referencia ISO 5457,
//! cuadro de rotulación ISO 7200, tabla de revisiones y notas generales. El plano está en mm
//! reales; la hoja se dibuja alrededor a la escala 1:`scale`.

use serde::{Deserialize, Serialize};

use crate::units::PositionMm;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SheetSize {
    A4,
    #[default]
    A3,
    A2,
    A1,
    A0,
}

impl SheetSize {
    pub const ALL: [Self; 5] = [Self::A4, Self::A3, Self::A2, Self::A1, Self::A0];

    pub fn label(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::A3 => "A3",
            Self::A2 => "A2",
            Self::A1 => "A1",
            Self::A0 => "A0",
        }
    }

    /// Lado largo y corto en mm (ISO 216).
    pub fn mm(self) -> (f64, f64) {
        match self {
            Self::A4 => (297.0, 210.0),
            Self::A3 => (420.0, 297.0),
            Self::A2 => (594.0, 420.0),
            Self::A1 => (841.0, 594.0),
            Self::A0 => (1189.0, 841.0),
        }
    }

    /// Zonas de referencia por el lado largo y el corto (ISO 5457).
    pub fn zones(self) -> (u32, u32) {
        match self {
            Self::A4 => (6, 4),
            Self::A3 => (8, 6),
            Self::A2 => (12, 8),
            Self::A1 => (16, 12),
            Self::A0 => (24, 16),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Orientation {
    #[default]
    Landscape,
    Portrait,
}

impl Orientation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Landscape => "Horizontal",
            Self::Portrait => "Vertical",
        }
    }
}

/// Campos del cuadro de rotulación (ISO 7200).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TitleBlock {
    pub title: String,
    pub subtitle: String,
    /// Número de identificación del plano: `PID-001`.
    pub number: String,
    pub owner: String,
    pub drawn_by: String,
    pub checked_by: String,
    pub approved_by: String,
    /// Fecha de emisión, AAAA-MM-DD.
    pub date: String,
    pub sheet: u32,
    pub sheets: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Revision {
    /// `A`, `B`, `0`, `1`…
    pub code: String,
    pub date: String,
    pub description: String,
    pub by: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sheet {
    /// Dibujar marco, zonas y cuadro de rotulación.
    pub show: bool,
    pub size: SheetSize,
    pub orientation: Orientation,
    /// Denominador de la escala: 20 → 1:20.
    pub scale: u32,
    /// Dónde cae la esquina superior izquierda de la hoja, en mm del plano.
    pub origin: PositionMm,
    pub title: TitleBlock,
    pub revisions: Vec<Revision>,
    /// Notas generales, numeradas en ese orden.
    pub notes: Vec<String>,
}

impl Default for Sheet {
    fn default() -> Self {
        Self {
            show: false,
            size: SheetSize::A3,
            orientation: Orientation::Landscape,
            scale: 20,
            origin: PositionMm { x: 0.0, y: 0.0 },
            title: TitleBlock {
                sheet: 1,
                sheets: 1,
                ..TitleBlock::default()
            },
            revisions: Vec::new(),
            notes: Vec::new(),
        }
    }
}

/// Margen del marco en mm de papel: 20 a la izquierda (para archivar) y 10 en los demás lados.
pub const MARGIN_LEFT: f64 = 20.0;
pub const MARGIN: f64 = 10.0;
/// Ancho del cuadro de rotulación en mm de papel (ISO 7200: 180 como máximo).
pub const TITLE_W: f64 = 180.0;

impl Sheet {
    /// Ancho y alto del papel en mm de papel.
    pub fn paper_mm(&self) -> (f64, f64) {
        let (long, short) = self.size.mm();
        match self.orientation {
            Orientation::Landscape => (long, short),
            Orientation::Portrait => (short, long),
        }
    }

    /// Zonas (columnas numeradas, filas con letra) según la orientación.
    pub fn zones(&self) -> (u32, u32) {
        let (long, short) = self.size.zones();
        match self.orientation {
            Orientation::Landscape => (long, short),
            Orientation::Portrait => (short, long),
        }
    }

    /// Ancho y alto de la hoja en mm del plano.
    pub fn plant_mm(&self) -> (f64, f64) {
        let (w, h) = self.paper_mm();
        let k = f64::from(self.scale.max(1));
        (w * k, h * k)
    }

    /// Una medida en mm de papel, en mm del plano.
    pub fn to_plant(&self, paper: f64) -> f64 {
        paper * f64::from(self.scale.max(1))
    }

    /// `1:20`.
    pub fn scale_text(&self) -> String {
        format!("1:{}", self.scale)
    }

    /// La zona ISO 5457 de un punto del plano: `C4`, o nada si cae fuera de la hoja.
    pub fn zone_of(&self, p: PositionMm) -> Option<String> {
        let (w, h) = self.plant_mm();
        let (x, y) = (p.x - self.origin.x, p.y - self.origin.y);
        if !(0.0..w).contains(&x) || !(0.0..h).contains(&y) {
            return None;
        }
        let (cols, rows) = self.zones();
        let col = (x / w * f64::from(cols)) as u32 + 1;
        let row = (y / h * f64::from(rows)) as u32;
        let letter = char::from(b'A' + row.min(25) as u8);
        Some(format!("{letter}{col}"))
    }

    /// La revisión vigente: la última de la tabla.
    pub fn revision(&self) -> &str {
        self.revisions.last().map_or("—", |r| r.code.as_str())
    }

    /// Qué está mal, si algo.
    pub fn problem(&self) -> Option<String> {
        if self.scale == 0 {
            Some("la escala debe ser mayor que cero (1:20, 1:50…)".into())
        } else if self.title.sheets > 0 && self.title.sheet > self.title.sheets {
            Some("la hoja no puede pasar del total de hojas".into())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_zones() {
        let mut s = Sheet::default();
        assert_eq!(s.paper_mm(), (420.0, 297.0));
        assert_eq!(s.plant_mm(), (8400.0, 5940.0));
        assert_eq!(
            s.zone_of(PositionMm { x: 10.0, y: 10.0 }).as_deref(),
            Some("A1")
        );
        assert_eq!(
            s.zone_of(PositionMm {
                x: 8399.0,
                y: 5939.0
            })
            .as_deref(),
            Some("F8")
        );
        assert_eq!(s.zone_of(PositionMm { x: -1.0, y: 0.0 }), None);
        s.orientation = Orientation::Portrait;
        assert_eq!(s.zones(), (6, 8));
        s.scale = 0;
        assert!(s.problem().is_some());
    }
}
