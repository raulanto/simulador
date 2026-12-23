//! Lectura y escritura de archivos `.brew.json`.

use std::path::Path;

use brew_core::Project;

use crate::error::StoreError;
use crate::migrations::migrate;

pub fn from_str(json: &str) -> Result<Project, StoreError> {
    from_value(serde_json::from_str(json)?)
}

/// Un documento ya leído (de un `.brew.json` o unido de un paquete): migra, lee y valida.
pub fn from_value(raw: serde_json::Value) -> Result<Project, StoreError> {
    let before_modules = raw.get("schema").and_then(serde_json::Value::as_u64) < Some(29);
    let doc = migrate(raw)?;
    let mut project: Project = serde_json::from_value(doc)?;
    // Un proyecto de antes de los módulos (ADR 0016) queda con los que realmente usa.
    if before_modules && project.modules.is_none() {
        project.modules = Some(brew_core::modules::detect(&project));
    }
    project.validate()?;
    Ok(project)
}

pub fn to_string(project: &Project) -> Result<String, StoreError> {
    project.validate()?;
    Ok(serde_json::to_string_pretty(project)?)
}

pub fn load(path: impl AsRef<Path>) -> Result<Project, StoreError> {
    from_str(&std::fs::read_to_string(path)?)
}

/// Escribe primero a un archivo temporal y luego lo renombra, para no dejar un proyecto a medias.
pub fn save(path: impl AsRef<Path>, project: &Project) -> Result<(), StoreError> {
    let path = path.as_ref();
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, to_string(project)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}
