//! Materiales de tubería con su rugosidad absoluta, límites de temperatura y para qué
//! servicios son aptos, y la conexión de los extremos.

use serde::{Deserialize, Serialize};

use super::Service;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Material {
    /// AISI 304, EN 1.4301.
    Ss304,
    /// AISI 316L, EN 1.4404.
    #[default]
    Ss316L,
    /// PVC-U.
    Pvc,
    /// PP-R.
    Pp,
    Pex,
    Copper,
    /// Manguera alimentaria (EPDM o silicona reforzada).
    FoodHose,
}

impl Material {
    pub const ALL: [Self; 7] = [
        Self::Ss304,
        Self::Ss316L,
        Self::Pvc,
        Self::Pp,
        Self::Pex,
        Self::Copper,
        Self::FoodHose,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ss304 => "Acero inoxidable AISI 304 (1.4301)",
            Self::Ss316L => "Acero inoxidable AISI 316L (1.4404)",
            Self::Pvc => "PVC-U",
            Self::Pp => "PP-R",
            Self::Pex => "PEX",
            Self::Copper => "Cobre",
            Self::FoodHose => "Manguera alimentaria",
        }
    }

    /// Código corto de la designación.
    pub fn code(self) -> &'static str {
        match self {
            Self::Ss304 => "SS304",
            Self::Ss316L => "SS316L",
            Self::Pvc => "PVC",
            Self::Pp => "PP",
            Self::Pex => "PEX",
            Self::Copper => "CU",
            Self::FoodHose => "MAN",
        }
    }

    /// Rugosidad absoluta, mm.
    pub fn roughness_mm(self) -> f64 {
        match self {
            Self::Ss304 | Self::Ss316L => 0.0015,
            Self::Pvc | Self::Copper => 0.0015,
            Self::Pp | Self::Pex => 0.007,
            Self::FoodHose => 0.01,
        }
    }

    /// Temperatura de servicio admisible, °C.
    pub fn temp_range_c(self) -> (f64, f64) {
        match self {
            Self::Ss304 | Self::Ss316L => (-40.0, 200.0),
            Self::Pvc => (0.0, 45.0),
            Self::Pp => (-10.0, 80.0),
            Self::Pex => (-10.0, 90.0),
            Self::Copper => (-40.0, 150.0),
            Self::FoodHose => (-20.0, 90.0),
        }
    }

    /// Velocidad de la onda de presión para el golpe de ariete, m/s.
    pub fn wave_speed(self) -> f64 {
        match self {
            Self::Ss304 | Self::Ss316L | Self::Copper => 1200.0,
            Self::Pvc => 400.0,
            Self::Pp | Self::Pex => 300.0,
            Self::FoodHose => 100.0,
        }
    }

    /// Por qué no sirve para `service`, si no sirve.
    pub fn unfit_for(self, service: Service) -> Option<&'static str> {
        match (self, service) {
            (Self::Pvc | Self::Pp | Self::Pex, Service::Steam) => {
                Some("un plástico no resiste vapor")
            }
            (Self::Copper, s) if s.hygienic() => {
                Some("el cobre no es apto en contacto con mosto, cerveza o CIP")
            }
            (Self::Pvc, Service::HotWater | Service::Cip) => Some("el PVC-U no pasa de 45 °C"),
            (Self::Ss304, Service::Cip) => Some("el CIP ácido o con cloruros pide 316L"),
            _ => None,
        }
    }
}

/// Unión de un extremo de la línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Joint {
    #[default]
    TriClamp,
    Din11851,
    Welded,
    Threaded,
    Flanged,
}

impl Joint {
    pub const ALL: [Self; 5] = [
        Self::TriClamp,
        Self::Din11851,
        Self::Welded,
        Self::Threaded,
        Self::Flanged,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::TriClamp => "Tri-clamp (ISO 2852 / DIN 32676)",
            Self::Din11851 => "Unión roscada sanitaria DIN 11851",
            Self::Welded => "Soldada (orbital TIG)",
            Self::Threaded => "Roscada (ISO 228-1)",
            Self::Flanged => "Bridada (EN 1092-1)",
        }
    }
}

/// Acabado interior según ASME BPE (Ra máximo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Finish {
    Sf1,
    Sf2,
    Sf3,
    Sf4,
    Sf5,
    Sf6,
}

impl Finish {
    pub const ALL: [Self; 6] = [
        Self::Sf1,
        Self::Sf2,
        Self::Sf3,
        Self::Sf4,
        Self::Sf5,
        Self::Sf6,
    ];

    /// Código y Ra máximo en µm.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sf1 => "SF1 · Ra ≤ 0,51 µm, mecánico",
            Self::Sf2 => "SF2 · Ra ≤ 0,64 µm, mecánico",
            Self::Sf3 => "SF3 · Ra ≤ 0,76 µm, mecánico",
            Self::Sf4 => "SF4 · Ra ≤ 0,38 µm, electropulido",
            Self::Sf5 => "SF5 · Ra ≤ 0,51 µm, electropulido",
            Self::Sf6 => "SF6 · Ra ≤ 0,64 µm, electropulido",
        }
    }
}
