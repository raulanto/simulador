//! Variable medida: la primera letra del tag según ANSI/ISA-5.1, su magnitud según ISO 80000 y
//! su unidad del SI. Es también el modelo que usa el motor para producir la lectura.

use serde::{Deserialize, Serialize};

use crate::units::Unit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SensorKind {
    Temperature,
    Level,
    Pressure,
    Flow,
    Density,
}

impl SensorKind {
    pub const ALL: [Self; 5] = [
        Self::Temperature,
        Self::Level,
        Self::Pressure,
        Self::Flow,
        Self::Density,
    ];

    /// Unidad del SI que corresponde a cada tipo de sensor.
    pub fn unit(self) -> Unit {
        match self {
            Self::Temperature => Unit::Celsius,
            Self::Level => Unit::Liter,
            Self::Pressure => Unit::Pascal,
            Self::Flow => Unit::LiterPerSecond,
            Self::Density => Unit::KilogramPerCubicMeter,
        }
    }

    /// Primera letra del tag (variable medida) según ANSI/ISA-5.1.
    pub fn letter(self) -> char {
        match self {
            Self::Temperature => 'T',
            Self::Level => 'L',
            Self::Pressure => 'P',
            Self::Flow => 'F',
            Self::Density => 'D',
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Temperature => "Temperatura",
            Self::Level => "Nivel",
            Self::Pressure => "Presión",
            Self::Flow => "Flujo",
            Self::Density => "Densidad",
        }
    }

    /// La magnitud exacta que se mide, con su símbolo y la parte de ISO 80000 que la define.
    pub fn quantity(self) -> &'static str {
        match self {
            Self::Temperature => "Temperatura Celsius t (ISO 80000-5)",
            Self::Level => "Nivel expresado como volumen de líquido V (ISO 80000-3)",
            Self::Pressure => "Presión manométrica p, relativa a la atmósfera (ISO 80000-4)",
            Self::Flow => "Caudal volumétrico q_V (ISO 80000-4)",
            Self::Density => "Densidad másica ρ (ISO 80000-4)",
        }
    }
}
