//! Punto de extensión de los procesos: cada módulo declara sus etapas, los equipos que usa y
//! qué material consume en cada etapa. La cocción es el primero; el envasado
//! (`packaging::Bottling`, E8) consume el lote de BT-301 y botellas, tapas, etiquetas y cajas.

use crate::equipment::EquipmentKind;
use crate::production::{Recipe, RecipeLine};
use crate::stage::Stage;

pub trait ProcessModule {
    fn name(&self) -> &'static str;
    /// Etapas que recorre, en orden.
    fn stages(&self) -> &'static [Stage];
    fn equipment(&self) -> &'static [EquipmentKind];
    /// Lo que se consume al entrar a `stage`.
    fn consumption<'r>(&self, recipe: &'r Recipe, stage: Stage) -> Vec<&'r RecipeLine> {
        if !self.stages().contains(&stage) {
            return Vec::new();
        }
        recipe.lines.iter().filter(|l| l.stage == stage).collect()
    }
}

/// Cocción, fermentación y madurado: E0 a E7 y el cierre.
pub struct Brewing;

impl ProcessModule for Brewing {
    fn name(&self) -> &'static str {
        "Cocción"
    }

    fn stages(&self) -> &'static [Stage] {
        &[
            Stage::E0Preparation,
            Stage::E1WaterHeating,
            Stage::E2Mashing,
            Stage::E3Lautering,
            Stage::E4Boil,
            Stage::E5CoolingPitching,
            Stage::E6Fermentation,
            Stage::E7Conditioning,
            Stage::E9BatchClosure,
        ]
    }

    fn equipment(&self) -> &'static [EquipmentKind] {
        use EquipmentKind::*;
        &[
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
        ]
    }
}

/// Módulos activos: la cocción y el envasado (ADR 0013).
pub const MODULES: &[&dyn ProcessModule] = &[&Brewing, &crate::packaging::Bottling];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::ElementId;

    #[test]
    fn brewing_leaves_packaging_out() {
        let line = |stage| RecipeLine {
            material_id: ElementId::new("m"),
            quantity: 1.0,
            stage,
            into: None,
        };
        let r = Recipe {
            id: ElementId::new("r"),
            name: "r".into(),
            volume_l: 20.0,
            lines: vec![line(Stage::E2Mashing), line(Stage::E8ReadyForPackaging)],
        };
        assert_eq!(Brewing.consumption(&r, Stage::E2Mashing).len(), 1);
        assert!(
            Brewing
                .consumption(&r, Stage::E8ReadyForPackaging)
                .is_empty()
        );
    }
}
