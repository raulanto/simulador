//! Etapas del lote, E0 a E9 (README §3).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Stage {
    E0Preparation,
    E1WaterHeating,
    E2Mashing,
    E3Lautering,
    E4Boil,
    E5CoolingPitching,
    E6Fermentation,
    E7Conditioning,
    /// Punto de extensión del envasado (fase 2). No se simula en la fase 1.
    E8ReadyForPackaging,
    E9BatchClosure,
}

impl Stage {
    pub const ALL: [Stage; 10] = [
        Self::E0Preparation,
        Self::E1WaterHeating,
        Self::E2Mashing,
        Self::E3Lautering,
        Self::E4Boil,
        Self::E5CoolingPitching,
        Self::E6Fermentation,
        Self::E7Conditioning,
        Self::E8ReadyForPackaging,
        Self::E9BatchClosure,
    ];

    pub fn code(self) -> &'static str {
        ["E0", "E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8", "E9"][self as usize]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::E0Preparation => "Preparación",
            Self::E1WaterHeating => "Calentamiento de agua",
            Self::E2Mashing => "Macerado",
            Self::E3Lautering => "Recirculado y lavado",
            Self::E4Boil => "Hervor",
            Self::E5CoolingPitching => "Enfriado e inoculación",
            Self::E6Fermentation => "Fermentación",
            Self::E7Conditioning => "Madurado y carbonatación",
            Self::E8ReadyForPackaging => "Listo para envasado",
            Self::E9BatchClosure => "Cierre del lote",
        }
    }

    /// Etapa siguiente; `None` en el cierre del lote.
    pub fn next(self) -> Option<Stage> {
        Self::ALL.get(self as usize + 1).copied()
    }
}

/// Condiciones de una etapa. Se pasa a la siguiente cuando se cumple la salida de esta
/// y la entrada de la siguiente. Una etapa sin regla solo avanza forzada.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StageRule {
    pub stage: Stage,
    pub entry: Vec<crate::condition::Condition>,
    pub exit: Vec<crate::condition::Condition>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_advance_in_order_and_end_at_closure() {
        let mut stage = Stage::E0Preparation;
        let mut codes = vec![stage.code()];
        while let Some(next) = stage.next() {
            assert!(next > stage);
            stage = next;
            codes.push(stage.code());
        }
        assert_eq!(stage, Stage::E9BatchClosure);
        assert_eq!(codes.len(), 10);
        assert_eq!(codes[8], "E8");
    }
}
