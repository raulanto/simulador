//! Anotaciones libres del plano: texto, llamada con línea de guía, cota, nube de revisión y
//! nota numerada. Los puntos están en mm del plano.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::units::PositionMm;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AnnotationKind {
    /// Texto en un punto.
    #[default]
    Text,
    /// Texto con línea de guía: el primer punto señala, el segundo lleva el texto.
    Callout,
    /// Cota entre dos puntos; el texto se agrega a la medida.
    Dimension,
    /// Nube de revisión alrededor del rectángulo de los dos puntos; el texto es la revisión.
    Cloud,
}

impl AnnotationKind {
    pub const ALL: [Self; 4] = [Self::Text, Self::Callout, Self::Dimension, Self::Cloud];

    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Texto",
            Self::Callout => "Llamada",
            Self::Dimension => "Cota",
            Self::Cloud => "Nube de revisión",
        }
    }

    /// Puntos que necesita.
    pub fn points(self) -> usize {
        match self {
            Self::Text => 1,
            _ => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Annotation {
    pub id: ElementId,
    pub kind: AnnotationKind,
    pub points: Vec<PositionMm>,
    #[serde(default)]
    pub text: String,
    /// Símbolo del banco (flecha de flujo, FC, venteo…) que se dibuja en el primer punto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

impl Annotation {
    /// Largo entre los dos puntos, en mm (para la cota).
    pub fn length_mm(&self) -> f64 {
        match self.points.as_slice() {
            [a, b, ..] => ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt(),
            _ => 0.0,
        }
    }
}
