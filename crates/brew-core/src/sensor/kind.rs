//! Variable medida: la primera letra del tag según ANSI/ISA-5.1, su magnitud según ISO 80000 y
//! su unidad del SI. Es también el modelo que usa el motor para producir la lectura. Las de
//! análisis (pH, oxígeno disuelto, conductividad, CO₂, turbidez) llevan la letra `A`.

use serde::{Deserialize, Serialize};

use crate::units::Unit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SensorKind {
    Temperature,
    Level,
    Pressure,
    Flow,
    Density,
    Ph,
    DissolvedOxygen,
    Conductivity,
    Co2,
    Turbidity,
}

impl SensorKind {
    pub const ALL: [Self; 10] = [
        Self::Temperature,
        Self::Level,
        Self::Pressure,
        Self::Flow,
        Self::Density,
        Self::Ph,
        Self::DissolvedOxygen,
        Self::Conductivity,
        Self::Co2,
        Self::Turbidity,
    ];

    /// Unidad del SI que corresponde a cada tipo de sensor.
    pub fn unit(self) -> Unit {
        match self {
            Self::Temperature => Unit::Celsius,
            Self::Level => Unit::Liter,
            Self::Pressure => Unit::Pascal,
            Self::Flow => Unit::LiterPerSecond,
            Self::Density => Unit::KilogramPerCubicMeter,
            Self::Ph => Unit::Ph,
            Self::DissolvedOxygen => Unit::MilligramPerLiter,
            Self::Conductivity => Unit::MicrosiemensPerCentimeter,
            Self::Co2 => Unit::GramPerLiter,
            Self::Turbidity => Unit::Ntu,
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
            Self::Ph | Self::DissolvedOxygen | Self::Conductivity | Self::Co2 | Self::Turbidity => {
                'A'
            }
        }
    }

    /// Es una variable de análisis (ISA-5.1 `A`).
    pub fn is_analysis(self) -> bool {
        self.letter() == 'A'
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Temperature => "Temperatura",
            Self::Level => "Nivel",
            Self::Pressure => "Presión",
            Self::Flow => "Flujo",
            Self::Density => "Densidad",
            Self::Ph => "pH",
            Self::DissolvedOxygen => "Oxígeno disuelto",
            Self::Conductivity => "Conductividad",
            Self::Co2 => "CO₂ disuelto",
            Self::Turbidity => "Turbidez",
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
            Self::Ph => "pH, cologaritmo de la actividad de iones hidrógeno (ISO 80000-9, anexo C)",
            Self::DissolvedOxygen => "Concentración másica de oxígeno disuelto γ(O₂) (ISO 80000-9)",
            Self::Conductivity => "Conductividad eléctrica κ, referida a 25 °C (ISO 80000-6)",
            Self::Co2 => "Concentración másica de CO₂ disuelto γ(CO₂) (ISO 80000-9)",
            Self::Turbidity => "Turbidez por nefelometría a 90° (ISO 7027-1)",
        }
    }
}
