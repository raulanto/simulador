use serde::{Deserialize, Serialize};

use crate::units::Unit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SensorKind {
    Temperature,
    Level,
    Pressure,
    Flow,
    Density,
}

impl SensorKind {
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
}
