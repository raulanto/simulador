//! Las etapas del proyecto en orden: nombre, código, siguiente, primera y última.

use super::Project;
use crate::stage::{Stage, StageDef};

impl Project {
    pub fn stage_def(&self, s: Stage) -> Option<&StageDef> {
        self.stage_defs.iter().find(|d| d.id == s)
    }

    /// Código de la etapa («E3»); el id si la etapa ya no está.
    pub fn stage_code(&self, s: Stage) -> String {
        self.stage_def(s)
            .map_or_else(|| s.to_string(), |d| d.code.clone())
    }

    /// «E3 · Recirculado y lavado».
    pub fn stage_text(&self, s: Stage) -> String {
        match self.stage_def(s) {
            Some(d) => format!("{} · {}", d.code, d.name),
            None => s.to_string(),
        }
    }

    pub fn stage_position(&self, s: Stage) -> Option<usize> {
        self.stage_defs.iter().position(|d| d.id == s)
    }

    /// La que sigue en la lista; `None` en la última.
    pub fn next_stage(&self, s: Stage) -> Option<Stage> {
        let i = self.stage_position(s)?;
        self.stage_defs.get(i + 1).map(|d| d.id)
    }

    pub fn first_stage(&self) -> Stage {
        self.stage_defs.first().map_or(Stage(0), |d| d.id)
    }

    pub fn last_stage(&self) -> Stage {
        self.stage_defs.last().map_or(Stage(0), |d| d.id)
    }

    /// Por código, sin distinguir mayúsculas (consola).
    pub fn stage_by_code(&self, code: &str) -> Option<Stage> {
        self.stage_defs
            .iter()
            .find(|d| d.code.eq_ignore_ascii_case(code))
            .map(|d| d.id)
    }
}

#[cfg(test)]
mod tests {
    use crate::Project;
    use crate::stage::{Stage, StageDef};

    #[test]
    fn order_is_the_list_not_the_id() {
        let mut p = Project::new("x");
        assert_eq!(
            p.next_stage(Stage::E0Preparation),
            Some(Stage::E1WaterHeating)
        );
        assert_eq!(p.last_stage(), Stage::E9BatchClosure);
        p.stage_defs = vec![StageDef::new(5, "B", "Dos"), StageDef::new(2, "A", "Uno")];
        assert_eq!(p.first_stage(), Stage(5));
        assert_eq!(p.next_stage(Stage(5)), Some(Stage(2)));
        assert_eq!(p.next_stage(Stage(2)), None);
        assert_eq!(p.stage_text(Stage(2)), "A · Uno");
        assert_eq!(p.stage_by_code("b"), Some(Stage(5)));
    }
}
