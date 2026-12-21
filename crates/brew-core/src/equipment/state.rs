use serde::{Deserialize, Serialize};

/// Estado de un equipo. Cada uno tiene un color fijo en la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EquipmentState {
    On,
    #[default]
    Off,
    /// Esperando autorización.
    Pending,
    Fault,
    Blocked,
}

impl EquipmentState {
    pub const ALL: [Self; 5] = [
        Self::On,
        Self::Off,
        Self::Pending,
        Self::Fault,
        Self::Blocked,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::On => "Encendido",
            Self::Off => "Apagado",
            Self::Pending => "Esperando autorización",
            Self::Fault => "Falla",
            Self::Blocked => "Bloqueado",
        }
    }

    /// Transiciones que un operador puede pedir. Falla y Bloqueado solo se salen al restablecer (fase 1c).
    pub fn can_go_to(self, to: EquipmentState) -> bool {
        use EquipmentState::*;
        matches!((self, to), (Off, On) | (On, Off) | (Pending, Off))
    }
}

#[cfg(test)]
mod tests {
    use super::EquipmentState::*;

    #[test]
    fn fault_and_blocked_cannot_be_operated() {
        for from in [Fault, Blocked] {
            assert!(!from.can_go_to(On));
            assert!(!from.can_go_to(Off));
        }
        assert!(Off.can_go_to(On));
        assert!(!On.can_go_to(On));
    }
}
