//! Unidades del SI y medidas del plano, en mm.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    Celsius,
    Liter,
    Pascal,
    LiterPerSecond,
    KilogramPerCubicMeter,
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
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Celsius => "°C",
            Self::Liter => "L",
            Self::Pascal => "Pa",
            Self::LiterPerSecond => "L/s",
            Self::KilogramPerCubicMeter => "kg/m³",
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
