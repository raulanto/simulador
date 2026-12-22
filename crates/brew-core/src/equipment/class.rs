//! Clase de equipo según la taxonomía de ISO 14224. Separa lo que es un recipiente de lo que es
//! una válvula, un equipo rotativo o uno eléctrico, y decide qué datos de diseño aplican.

use serde::{Deserialize, Serialize};

use super::EquipmentKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EquipmentClass {
    Vessel,
    Valve,
    Pump,
    Fan,
    ElectricHeater,
    HeatExchanger,
    Refrigeration,
    Accessory,
}

/// Cómo se agrupan las clases en el catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ClassGroup {
    Vessels,
    Valves,
    Rotating,
    Electrical,
    HeatTransfer,
    Accessories,
}

impl ClassGroup {
    pub const ALL: [Self; 6] = [
        Self::Vessels,
        Self::Valves,
        Self::Rotating,
        Self::Electrical,
        Self::HeatTransfer,
        Self::Accessories,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Vessels => "Recipientes",
            Self::Valves => "Válvulas",
            Self::Rotating => "Equipos rotativos",
            Self::Electrical => "Equipos eléctricos",
            Self::HeatTransfer => "Transferencia de calor",
            Self::Accessories => "Accesorios",
        }
    }
}

impl EquipmentClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vessel => "Recipiente o tanque",
            Self::Valve => "Válvula",
            Self::Pump => "Bomba",
            Self::Fan => "Ventilador",
            Self::ElectricHeater => "Calentador eléctrico",
            Self::HeatExchanger => "Intercambiador de calor",
            Self::Refrigeration => "Unidad de refrigeración",
            Self::Accessory => "Accesorio",
        }
    }

    pub fn group(self) -> ClassGroup {
        match self {
            Self::Vessel => ClassGroup::Vessels,
            Self::Valve => ClassGroup::Valves,
            Self::Pump | Self::Fan => ClassGroup::Rotating,
            Self::ElectricHeater => ClassGroup::Electrical,
            Self::HeatExchanger | Self::Refrigeration => ClassGroup::HeatTransfer,
            Self::Accessory => ClassGroup::Accessories,
        }
    }

    /// Consume energía eléctrica: lleva tensión, fases y grado IP.
    pub fn is_electrical(self) -> bool {
        matches!(
            self,
            Self::Pump | Self::Fan | Self::ElectricHeater | Self::Refrigeration
        )
    }
}

impl EquipmentKind {
    pub fn class(self) -> EquipmentClass {
        match self {
            Self::Tank | Self::Fermenter | Self::BrightTank => EquipmentClass::Vessel,
            Self::Valve => EquipmentClass::Valve,
            Self::Pump => EquipmentClass::Pump,
            Self::ExhaustFan => EquipmentClass::Fan,
            Self::Heater => EquipmentClass::ElectricHeater,
            Self::HeatExchanger => EquipmentClass::HeatExchanger,
            Self::Chiller => EquipmentClass::Refrigeration,
            Self::Sparger | Self::Generic => EquipmentClass::Accessory,
        }
    }
}
