//! `SetStages`: la lista de etapas del proyecto y sus condiciones, de una vez (alta, edición,
//! orden y bajas). Se rechaza si deja la lista vacía, repite id o código, deja una regla sin su
//! etapa o quita una etapa que una receta usa.

use std::collections::BTreeSet;

use super::Edit;
use super::params::validated;
use crate::command::CommandError;
use crate::project::Project;
use crate::stage::{StageDef, StageRule};

fn bad(msg: String) -> CommandError {
    CommandError::InvalidParameter(msg)
}

pub(super) fn set_stages(
    p: &Project,
    defs: &[StageDef],
    rules: &[StageRule],
) -> Result<Edit, CommandError> {
    if defs.is_empty() {
        return Err(bad("el proyecto necesita al menos una etapa".into()));
    }
    let mut ids = BTreeSet::new();
    let mut codes = BTreeSet::new();
    for d in defs {
        if d.code.trim().is_empty() || d.name.trim().is_empty() {
            return Err(bad("cada etapa necesita código y nombre".into()));
        }
        if !ids.insert(d.id) || !codes.insert(d.code.to_lowercase()) {
            return Err(bad(format!("la etapa {} está repetida", d.code)));
        }
        if let Some(seq) = &d.sequence
            && p.sequence(seq).is_none()
        {
            return Err(bad(format!(
                "la etapa {} usa una secuencia que no existe",
                d.code
            )));
        }
    }
    if let Some(r) = rules.iter().find(|r| !ids.contains(&r.stage)) {
        return Err(bad(format!(
            "hay condiciones de la etapa {} que ya no está",
            r.stage
        )));
    }
    for r in &p.recipes {
        if let Some(l) = r.lines.iter().find(|l| !ids.contains(&l.stage)) {
            return Err(bad(format!(
                "la receta «{}» consume en {}, que se quitaría",
                r.name,
                p.stage_text(l.stage)
            )));
        }
    }
    validated(
        p,
        Edit::Stages {
            from: Box::new((p.stage_defs.clone(), p.stages.clone())),
            to: Box::new((defs.to_vec(), rules.to_vec())),
        },
    )
}
