//! Etapas del proceso, definidas por proyecto (ADR 0005). `Stage` es un id estable de la
//! etapa (no su posición): el orden y los nombres viven en `Project::stage_defs`. La plantilla
//! cervecera trae E0 a E9 con ids 0 a 9 (README §3); las constantes de abajo son esos ids.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawStage", into = "u16")]
pub struct Stage(pub u16);

/// Hasta el esquema 13 una etapa se guardaba por el nombre de la variante (`"E2Mashing"`).
#[derive(Deserialize)]
#[serde(untagged)]
enum RawStage {
    Id(u16),
    Old(String),
}

const OLD_NAMES: [&str; 10] = [
    "E0Preparation",
    "E1WaterHeating",
    "E2Mashing",
    "E3Lautering",
    "E4Boil",
    "E5CoolingPitching",
    "E6Fermentation",
    "E7Conditioning",
    "E8ReadyForPackaging",
    "E9BatchClosure",
];

impl TryFrom<RawStage> for Stage {
    type Error = String;

    fn try_from(raw: RawStage) -> Result<Self, String> {
        match raw {
            RawStage::Id(n) => Ok(Stage(n)),
            RawStage::Old(name) => OLD_NAMES
                .iter()
                .position(|n| *n == name)
                .map(|i| Stage(i as u16))
                .ok_or_else(|| format!("etapa desconocida «{name}»")),
        }
    }
}

impl From<Stage> for u16 {
    fn from(s: Stage) -> u16 {
        s.0
    }
}

/// Sin el proyecto a mano (textos viejos de la bitácora): «E3».
impl std::fmt::Display for Stage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "E{}", self.0)
    }
}

// Ids de las etapas de la plantilla cervecera (y de los proyectos sin lista propia).
#[allow(non_upper_case_globals)]
impl Stage {
    pub const E0Preparation: Stage = Stage(0);
    pub const E1WaterHeating: Stage = Stage(1);
    pub const E2Mashing: Stage = Stage(2);
    pub const E3Lautering: Stage = Stage(3);
    pub const E4Boil: Stage = Stage(4);
    pub const E5CoolingPitching: Stage = Stage(5);
    pub const E6Fermentation: Stage = Stage(6);
    pub const E7Conditioning: Stage = Stage(7);
    /// Punto de extensión del envasado (fase 2). No se simula en la fase 1.
    pub const E8ReadyForPackaging: Stage = Stage(8);
    pub const E9BatchClosure: Stage = Stage(9);
}

/// Una etapa del proyecto. El orden de la lista es el orden del proceso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageDef {
    pub id: Stage,
    pub code: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Color de la etapa en la franja, `#RRGGBB`; sin él, el del tema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Si se puede forzar (con el permiso «Forzar etapa»).
    #[serde(default = "yes")]
    pub can_force: bool,
    /// Secuencia que arranca al entrar, si no corre otra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<ElementId>,
}

fn yes() -> bool {
    true
}

impl StageDef {
    pub fn new(id: u16, code: &str, name: &str) -> Self {
        StageDef {
            id: Stage(id),
            code: code.into(),
            name: name.into(),
            description: String::new(),
            color: None,
            can_force: true,
            sequence: None,
        }
    }
}

/// E0 a E9 de la cervecería (README §3).
pub fn brewing_stages() -> Vec<StageDef> {
    [
        "Preparación",
        "Calentamiento de agua",
        "Macerado",
        "Recirculado y lavado",
        "Hervor",
        "Enfriado e inoculación",
        "Fermentación",
        "Madurado y carbonatación",
        "Listo para envasado",
        "Cierre del lote",
    ]
    .iter()
    .enumerate()
    .map(|(i, name)| StageDef::new(i as u16, &format!("E{i}"), name))
    .collect()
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
    fn old_names_and_ids_read_the_same() {
        let old: Stage = serde_json::from_str("\"E8ReadyForPackaging\"").unwrap_or(Stage(99));
        let new: Stage = serde_json::from_str("8").unwrap_or(Stage(99));
        assert_eq!((old, new), (Stage::E8ReadyForPackaging, Stage(8)));
        assert_eq!(serde_json::to_string(&old).unwrap_or_default(), "8");
        assert!(serde_json::from_str::<Stage>("\"E10\"").is_err());
        let all = brewing_stages();
        assert_eq!((all.len(), all[8].code.as_str()), (10, "E8"));
    }
}
