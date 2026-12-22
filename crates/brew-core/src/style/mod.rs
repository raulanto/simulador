//! Aspecto de los elementos en el plano: forma, colores, borde, opacidad, visible y bloqueado.
//! No reemplaza el color de estado: ese lo pinta la interfaz en la etiqueta y no se edita.

mod color;
mod constraints;
pub mod orient;

pub use color::Color;
pub use constraints::{Constraints, Pin};

use serde::{Deserialize, Serialize};

/// Silueta del equipo. `Auto` dibuja la que corresponde a su tipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Shape {
    #[default]
    Auto,
    Rect,
    /// Rectángulo con esquinas redondeadas (`Style::radius_mm`).
    Rounded,
    Ellipse,
    /// Recipiente cilíndrico: tapas redondeadas arriba y abajo.
    Cylinder,
    /// Tanque cónico: fondo en punta.
    Cone,
}

impl Shape {
    pub const ALL: [Shape; 6] = [
        Shape::Auto,
        Shape::Rect,
        Shape::Rounded,
        Shape::Ellipse,
        Shape::Cylinder,
        Shape::Cone,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Shape::Auto => "Según el tipo",
            Shape::Rect => "Rectángulo",
            Shape::Rounded => "Redondeado",
            Shape::Ellipse => "Elipse",
            Shape::Cylinder => "Cilindro",
            Shape::Cone => "Cónico",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Line {
    #[default]
    Solid,
    Dashed,
}

/// Aspecto de un equipo. Lo que vale `None` usa el color del tema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub shape: Shape,
    /// Radio de las esquinas para `Shape::Rounded`, en mm.
    pub radius_mm: f64,
    pub fill: Option<Color>,
    pub stroke: Option<Color>,
    /// Grosor del borde en mm del plano; 0 usa el del tema.
    pub stroke_mm: f64,
    pub line: Line,
    /// De 0 (transparente) a 1.
    pub opacity: f64,
    pub hidden: bool,
    /// Bloqueado: no se mueve, no cambia de tamaño y no se borra.
    pub locked: bool,
    /// Giro en grados, en el sentido de las agujas del reloj: 0, 90, 180 o 270.
    pub rotation: u16,
    /// Espejado: entradas y salidas cambian de lado.
    pub mirrored: bool,
    /// Símbolo del banco (`drawing::library`) con que se dibuja; sin él, el de su modelo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            shape: Shape::Auto,
            radius_mm: 0.0,
            fill: None,
            stroke: None,
            stroke_mm: 0.0,
            line: Line::Solid,
            opacity: 1.0,
            hidden: false,
            locked: false,
            rotation: 0,
            mirrored: false,
            symbol: None,
        }
    }
}

impl Style {
    /// Valores dentro de rango, o el motivo del rechazo.
    pub fn check(&self) -> Result<(), &'static str> {
        let finite = [self.radius_mm, self.stroke_mm, self.opacity]
            .iter()
            .all(|v| v.is_finite());
        if !finite || self.radius_mm < 0.0 || self.stroke_mm < 0.0 {
            return Err("radio y grosor deben ser números no negativos");
        }
        if !(0.0..=1.0).contains(&self.opacity) {
            return Err("la opacidad va de 0 a 1");
        }
        if !orient::ROTATIONS.contains(&self.rotation) {
            return Err("el giro va en cuartos de vuelta: 0, 90, 180 o 270°");
        }
        Ok(())
    }
}

/// Aspecto de una tubería o señal.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PipeStyle {
    /// `None`: color del fluido según el tema.
    pub color: Option<Color>,
    /// Grosor en mm del plano; 0 usa el del tema.
    pub width_mm: f64,
    pub line: Line,
    pub hidden: bool,
}

impl PipeStyle {
    pub fn check(&self) -> Result<(), &'static str> {
        if !self.width_mm.is_finite() || self.width_mm < 0.0 {
            return Err("el grosor debe ser un número no negativo");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_rejects_out_of_range_values() {
        assert!(Style::default().check().is_ok());
        let bad = |f: fn(&mut Style)| {
            let mut s = Style::default();
            f(&mut s);
            s.check().is_err()
        };
        assert!(bad(|s| s.opacity = 1.5));
        assert!(bad(|s| s.radius_mm = -1.0));
        assert!(bad(|s| s.stroke_mm = f64::NAN));
        assert!(
            PipeStyle {
                width_mm: -2.0,
                ..Default::default()
            }
            .check()
            .is_err()
        );
    }

    #[test]
    fn missing_fields_load_as_defaults() {
        let s: Result<Style, _> = serde_json::from_str(r##"{"fill":"#336699"}"##);
        let s = s.unwrap_or_default();
        assert_eq!(s.fill, Some(Color(0x336699)));
        assert_eq!(s.opacity, 1.0);
        assert_eq!(s.shape, Shape::Auto);
    }
}
