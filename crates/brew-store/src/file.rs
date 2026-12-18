//! Lectura y escritura de archivos `.brew.json`.

use std::path::Path;

use brew_core::Project;

use crate::error::StoreError;
use crate::migrations::migrate;

pub fn from_str(json: &str) -> Result<Project, StoreError> {
    let doc = migrate(serde_json::from_str(json)?)?;
    let project: Project = serde_json::from_value(doc)?;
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
