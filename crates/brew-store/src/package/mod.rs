//! Paquete `Nombre.brewproj/` para exportar e importar (ADR 0017): `manifest.json`, un archivo
//! por parte con sangría y llaves en orden, y `assets/`. El proyecto sigue viviendo en la base;
//! esto es intercambio. Al importar se une el documento y corren las migraciones de siempre.

mod parts;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use brew_core::Project;
use serde_json::{Map, Value};

pub use parts::{MANIFEST_FIELDS, PARTS, Part, Split, join, part_of, split};

use crate::error::StoreError;

/// Versión del formato del paquete (no del esquema del proyecto).
pub const FORMAT: u64 = 1;
const MANIFEST: &str = "manifest.json";
const ASSETS: &str = "assets";

fn bad(why: impl Into<String>) -> StoreError {
    StoreError::Package(why.into())
}

/// Si `dir` es un paquete nuestro: carpeta con `manifest.json` que declara `brewproj`.
pub fn is_package(dir: &Path) -> bool {
    fs::read_to_string(dir.join(MANIFEST))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .is_some_and(|m| m.get("brewproj").is_some())
}

fn pretty(v: &Value) -> Result<String, StoreError> {
    // `serde_json::Map` ordena las llaves: el mismo proyecto da los mismos bytes.
    Ok(serde_json::to_string_pretty(v)? + "\n")
}

fn with_suffix(target: &Path, suffix: &str) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    target.with_file_name(name)
}

/// Quita una carpeta solo si es un paquete nuestro; si no, se niega.
fn remove_package(dir: &Path) -> Result<(), StoreError> {
    if !dir.exists() {
        return Ok(());
    }
    if !is_package(dir) {
        return Err(bad(format!(
            "{} existe y no es un paquete .brewproj: no se toca",
            dir.display()
        )));
    }
    Ok(fs::remove_dir_all(dir)?)
}

/// Escribe el paquete en una carpeta temporal y la pone en su lugar con un renombrado. Una
/// carpeta existente que no sea un paquete nunca se borra; sus `assets/` se conservan.
pub fn export(project: &Project, target: &Path, id: &str) -> Result<(), StoreError> {
    if target.extension().and_then(|e| e.to_str()) != Some("brewproj") {
        return Err(bad("el paquete debe terminar en .brewproj"));
    }
    if target.exists() && !is_package(target) {
        return Err(bad(format!(
            "{} existe y no es un paquete .brewproj: no se toca",
            target.display()
        )));
    }
    project.validate()?;
    let doc = serde_json::to_value(project)?;
    let (mut manifest, files) = split(&doc)?;
    manifest.insert("brewproj".into(), Value::from(FORMAT));
    manifest.insert("id".into(), Value::from(id));
    manifest.insert("app".into(), Value::from(env!("CARGO_PKG_VERSION")));
    manifest.insert(
        "parts".into(),
        Value::from(files.keys().map(|f| Value::from(*f)).collect::<Vec<_>>()),
    );
    let tmp = with_suffix(target, ".tmp");
    remove_package(&tmp)?;
    fs::create_dir_all(tmp.join(ASSETS))?;
    // El manifiesto primero: una carpeta temporal a medias se reconoce y se limpia la próxima vez.
    fs::write(tmp.join(MANIFEST), pretty(&Value::Object(manifest))?)?;
    for (file, part) in &files {
        fs::write(tmp.join(file), pretty(part)?)?;
    }
    if target.join(ASSETS).is_dir() {
        for e in fs::read_dir(target.join(ASSETS))?.flatten() {
            if e.path().is_file() {
                fs::copy(e.path(), tmp.join(ASSETS).join(e.file_name()))?;
            }
        }
    }
    let old = with_suffix(target, ".old");
    remove_package(&old)?;
    if target.exists() {
        fs::rename(target, &old)?;
    }
    fs::rename(&tmp, target)?;
    remove_package(&old)
}

/// Lee un paquete: une las partes, migra y valida como un `.brew.json`.
pub fn import(dir: &Path) -> Result<Project, StoreError> {
    let text = fs::read_to_string(dir.join(MANIFEST)).map_err(|_| {
        bad(format!(
            "{} no es un paquete: falta {MANIFEST}",
            dir.display()
        ))
    })?;
    let manifest: Map<String, Value> =
        serde_json::from_str(&text).map_err(|e| bad(format!("{MANIFEST} dañado: {e}")))?;
    match manifest.get("brewproj").and_then(Value::as_u64) {
        Some(FORMAT) => {}
        Some(v) => {
            return Err(bad(format!(
                "paquete de formato {v}, esta versión lee {FORMAT}"
            )));
        }
        None => return Err(bad(format!("{MANIFEST} no declara «brewproj»"))),
    }
    let mut files = BTreeMap::new();
    for p in &PARTS {
        let path = dir.join(p.file);
        let text = fs::read_to_string(&path).map_err(|_| bad(format!("falta {}", p.file)))?;
        let v: Value =
            serde_json::from_str(&text).map_err(|e| bad(format!("{} dañado: {e}", p.file)))?;
        files.insert(p.file.to_string(), v);
    }
    crate::file::from_value(join(&manifest, &files)?)
}

#[cfg(test)]
mod tests;
