//! Unidades del SI (las que guarda el dominio), unidades de visualización con su conversión
//! (`display.rs`) y medidas del plano, en mm.

pub mod display;

pub use display::{DisplayUnit, UnitContext};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    Celsius,
    Liter,
    Pascal,
    LiterPerSecond,
    KilogramPerCubicMeter,
    /// pH, adimensional.
    Ph,
    MilligramPerLiter,
    MicrosiemensPerCentimeter,
    GramPerLiter,
    /// Unidad nefelométrica de turbidez (ISO 7027-1).
    Ntu,
}

impl Unit {
    /// Código UCUM (Unified Code for Units of Measure), el que se guarda y se intercambia.
    pub fn ucum(self) -> &'static str {
        match self {
            Self::Celsius => "Cel",
            Self::Liter => "L",
            Self::Pascal => "Pa",
            Self::LiterPerSecond => "L/s",
            Self::KilogramPerCubicMeter => "kg/m3",
            Self::Ph => "[pH]",
            Self::MilligramPerLiter => "mg/L",
            Self::MicrosiemensPerCentimeter => "uS/cm",
            Self::GramPerLiter => "g/L",
            // UCUM no define la NTU: va como anotación.
            Self::Ntu => "{NTU}",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Celsius => "°C",
            Self::Liter => "L",
            Self::Pascal => "Pa",
            Self::LiterPerSecond => "L/s",
            Self::KilogramPerCubicMeter => "kg/m³",
            Self::Ph => "pH",
            Self::MilligramPerLiter => "mg/L",
            Self::MicrosiemensPerCentimeter => "µS/cm",
            Self::GramPerLiter => "g/L",
            Self::Ntu => "NTU",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PositionMm {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SizeMm {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Range {
    pub min: f64,
    pub max: f64,
}
