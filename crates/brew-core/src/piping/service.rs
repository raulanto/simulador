//! Servicio (fluido) de una línea: código para la designación, color de identificación según
//! ISO 20560-1 / DIN 2403, propiedades de referencia y velocidad recomendada.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Service {
    /// Agua de red, fría.
    Water,
    HotWater,
    #[default]
    Wort,
    Beer,
    /// Solución de glicol para enfriar.
    Glycol,
    Co2,
    Air,
    /// Limpieza en sitio: soda o ácido.
    Cip,
    Steam,
}

/// Grupo de color de ISO 20560-1 (el color básico de identificación).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorGroup {
    /// Agua: verde.
    Water,
    /// Vapor: gris plata.
    Steam,
    /// Gases excepto aire: amarillo ocre.
    Gas,
    /// Aire: azul claro.
    Air,
    /// Ácidos y álcalis: violeta.
    AcidAlkali,
    /// Otros líquidos (alimentos): negro.
    OtherLiquid,
}

impl ColorGroup {
    /// RGB del color básico; el plano lo aclara en tema oscuro.
    pub fn rgb(self) -> u32 {
        match self {
            Self::Water => 0x2E8B57,
            Self::Steam => 0x9EA3A8,
            Self::Gas => 0xC8A23C,
            Self::Air => 0x6FB7E0,
            Self::AcidAlkali => 0x8A5CC2,
            Self::OtherLiquid => 0x3A3A3A,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Water => "Verde (agua)",
            Self::Steam => "Gris plata (vapor)",
            Self::Gas => "Amarillo ocre (gases)",
            Self::Air => "Azul claro (aire)",
            Self::AcidAlkali => "Violeta (ácidos y álcalis)",
            Self::OtherLiquid => "Negro (otros líquidos)",
        }
    }
}

impl Service {
    pub const ALL: [Self; 9] = [
        Self::Water,
        Self::HotWater,
        Self::Wort,
        Self::Beer,
        Self::Glycol,
        Self::Co2,
        Self::Air,
        Self::Cip,
        Self::Steam,
    ];

    /// Código de la designación de la línea.
    pub fn code(self) -> &'static str {
        match self {
            Self::Water => "AGF",
            Self::HotWater => "AGC",
            Self::Wort => "MOS",
            Self::Beer => "CER",
            Self::Glycol => "GLI",
            Self::Co2 => "CO2",
            Self::Air => "AIR",
            Self::Cip => "CIP",
            Self::Steam => "VAP",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Water => "Agua fría",
            Self::HotWater => "Agua caliente",
            Self::Wort => "Mosto",
            Self::Beer => "Cerveza",
            Self::Glycol => "Glicol",
            Self::Co2 => "CO₂",
            Self::Air => "Aire comprimido",
            Self::Cip => "CIP (soda o ácido)",
            Self::Steam => "Vapor",
        }
    }

    pub fn color(self) -> ColorGroup {
        match self {
            Self::Water | Self::HotWater => ColorGroup::Water,
            Self::Steam => ColorGroup::Steam,
            Self::Co2 => ColorGroup::Gas,
            Self::Air => ColorGroup::Air,
            Self::Cip => ColorGroup::AcidAlkali,
            Self::Wort | Self::Beer | Self::Glycol => ColorGroup::OtherLiquid,
        }
    }

    pub fn is_gas(self) -> bool {
        matches!(self, Self::Co2 | Self::Air | Self::Steam)
    }

    /// Producto o limpieza en contacto con producto: pide diseño sanitario (ASME BPE).
    pub fn hygienic(self) -> bool {
        matches!(self, Self::Wort | Self::Beer | Self::Cip)
    }

    /// Temperatura de operación típica, °C.
    pub fn temp_c(self) -> f64 {
        match self {
            Self::Water | Self::Air | Self::Co2 => 15.0,
            Self::HotWater => 78.0,
            Self::Wort => 66.0,
            Self::Beer => 4.0,
            Self::Glycol => -2.0,
            Self::Cip => 80.0,
            Self::Steam => 133.0,
        }
    }

    /// Densidad de referencia, kg/m³.
    pub fn density(self) -> f64 {
        match self {
            Self::Water | Self::HotWater | Self::Cip => 1000.0,
            Self::Wort => 1050.0,
            Self::Beer => 1010.0,
            Self::Glycol => 1040.0,
            Self::Co2 => 1.8,
            Self::Air => 1.2,
            Self::Steam => 1.5,
        }
    }

    /// Viscosidad dinámica de referencia, Pa·s.
    pub fn viscosity(self) -> f64 {
        match self {
            Self::Water | Self::Cip => 1.0e-3,
            Self::HotWater => 0.37e-3,
            Self::Wort => 1.6e-3,
            Self::Beer => 1.8e-3,
            Self::Glycol => 4.0e-3,
            Self::Co2 => 1.5e-5,
            Self::Air => 1.8e-5,
            Self::Steam => 1.3e-5,
        }
    }

    /// Velocidad recomendada, m/s: líquidos sanitarios 1,5–3 (CIP pide ≥ 1,5), otros
    /// líquidos 0,5–3, gases 5–20 y vapor 15–35.
    pub fn velocity_range(self) -> (f64, f64) {
        match self {
            Self::Wort | Self::Beer | Self::Cip => (1.5, 3.0),
            Self::Water | Self::HotWater | Self::Glycol => (0.5, 3.0),
            Self::Co2 | Self::Air => (5.0, 20.0),
            Self::Steam => (15.0, 35.0),
        }
    }

    /// Punto de congelamiento, °C (glicol al 30 %).
    pub fn freezes_at_c(self) -> Option<f64> {
        match self {
            Self::Glycol => Some(-13.0),
            Self::Water | Self::Wort | Self::Beer => Some(0.0),
            _ => None,
        }
    }
}

impl Service {
    /// El servicio más probable de una línea por sus puertos y equipos: glicol y CO₂ por el
    /// puerto, agua de red desde una toma, cerveza desde o hacia fermentador o madurado, y si
    /// no, mosto.
    pub fn guess(
        ports: (&str, &str),
        kinds: (Option<crate::EquipmentKind>, Option<crate::EquipmentKind>),
        from_supply: bool,
    ) -> Self {
        use crate::EquipmentKind::{BrightTank, Chiller, Fermenter};
        let any = |p: &str| ports.0.starts_with(p) || ports.1.starts_with(p);
        if any("glycol") || kinds.0 == Some(Chiller) {
            Self::Glycol
        } else if any("co2") {
            Self::Co2
        } else if from_supply {
            Self::Water
        } else if matches!(kinds.0, Some(Fermenter | BrightTank)) || kinds.1 == Some(BrightTank) {
            Self::Beer
        } else {
            Self::Wort
        }
    }
}
