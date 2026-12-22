use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EquipmentKind {
    Tank,
    HeatExchanger,
    Fermenter,
    BrightTank,
    Pump,
    Heater,
    ExhaustFan,
    Sparger,
    Chiller,
    Valve,
    /// Elemento del banco de símbolos sin física propia (accesorio, motor, sólidos, varios): el
    /// fluido lo atraviesa como a una tubería.
    Generic,
}

impl EquipmentKind {
    pub const ALL: [Self; 11] = [
        Self::Tank,
        Self::Fermenter,
        Self::BrightTank,
        Self::Valve,
        Self::Pump,
        Self::ExhaustFan,
        Self::Heater,
        Self::HeatExchanger,
        Self::Chiller,
        Self::Sparger,
        Self::Generic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Tank => "Olla",
            Self::HeatExchanger => "Intercambiador",
            Self::Fermenter => "Fermentador",
            Self::BrightTank => "Tanque de madurado",
            Self::Pump => "Bomba",
            Self::Heater => "Resistencia",
            Self::ExhaustFan => "Extractor",
            Self::Sparger => "Difusor",
            Self::Chiller => "Enfriador",
            Self::Valve => "Válvula",
            Self::Generic => "Elemento",
        }
    }
}
