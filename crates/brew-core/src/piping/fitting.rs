//! Accesorios en línea con su coeficiente de pérdida K (valores típicos de Crane TP-410 para
//! DN 15–50, completamente abiertos).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fitting {
    Elbow90,
    Elbow45,
    /// Tee, paso directo.
    Tee,
    Reducer,
    /// Válvula de bola o mariposa en línea, abierta.
    Valve,
    Filter,
    SightGlass,
    Check,
}

impl Fitting {
    pub const ALL: [Self; 8] = [
        Self::Elbow90,
        Self::Elbow45,
        Self::Tee,
        Self::Reducer,
        Self::Valve,
        Self::Filter,
        Self::SightGlass,
        Self::Check,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Elbow90 => "Codo 90° radio largo",
            Self::Elbow45 => "Codo 45°",
            Self::Tee => "Tee (paso directo)",
            Self::Reducer => "Reducción concéntrica",
            Self::Valve => "Válvula en línea (abierta)",
            Self::Filter => "Filtro en línea",
            Self::SightGlass => "Mirilla",
            Self::Check => "Válvula check",
        }
    }

    pub fn k(self) -> f64 {
        match self {
            Self::Elbow90 => 0.45,
            Self::Elbow45 => 0.25,
            Self::Tee => 0.6,
            Self::Reducer => 0.5,
            Self::Valve => 0.2,
            Self::Filter => 2.0,
            Self::SightGlass => 0.5,
            Self::Check => 2.0,
        }
    }
}
