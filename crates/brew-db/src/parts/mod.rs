//! El proyecto guardado por partes (ADR 0017): una fila por parte del paquete
//! (`brew_store::package::PARTS`) más el manifiesto. Al guardar se escriben solo las partes
//! cuyo contenido cambió, en la transacción del guardado. Al abrir se unen y corren las
//! migraciones de siempre. La columna `projects.document` queda como estaba antes de la
//! versión 7 de la base (respaldo), y se lee solo si un proyecto no tiene partes.

use std::collections::BTreeMap;

use brew_core::Project;
use brew_store::package::{join, split};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Map, Value};

use crate::error::DbError;

/// Nombre de la fila del manifiesto (esquema, nombre, modo y módulos).
pub(crate) const MANIFEST: &str = "manifest";

/// Escribe las partes de `project` que cambiaron y devuelve cuántas escribió.
pub(crate) fn write(conn: &Connection, id: &str, project: &Project) -> Result<usize, DbError> {
    let doc = serde_json::to_value(project)?;
    let (manifest, files) = split(&doc)?;
    let mut q = conn.prepare_cached(
        "INSERT INTO project_parts (project_id, part, content) VALUES (?1, ?2, ?3)
         ON CONFLICT (project_id, part) DO UPDATE
         SET content = excluded.content, rev = rev + 1, updated = datetime('now')
         WHERE content <> excluded.content",
    )?;
    let mut n = q.execute(params![
        id,
        MANIFEST,
        serde_json::to_string(&Value::Object(manifest))?
    ])?;
    for (file, part) in &files {
        n += q.execute(params![id, file, serde_json::to_string(part)?])?;
    }
    Ok(n)
}

/// El documento unido, si el proyecto tiene partes.
pub(crate) fn read(conn: &Connection, id: &str) -> Result<Option<Value>, DbError> {
    let mut q =
        conn.prepare_cached("SELECT part, content FROM project_parts WHERE project_id = ?1")?;
    let rows: Vec<(String, String)> = q
        .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut manifest = Map::new();
    let mut files = BTreeMap::new();
    for (part, content) in rows {
        let v: Value = serde_json::from_str(&content)?;
        if part == MANIFEST {
            manifest = v.as_object().cloned().unwrap_or_default();
        } else {
            files.insert(part, v);
        }
    }
    Ok(Some(join(&manifest, &files)?))
}

/// El documento del proyecto: unido de sus partes o, si no tiene, el de la columna vieja.
pub(crate) fn document(conn: &Connection, id: &str) -> Result<Option<Value>, DbError> {
    if let Some(v) = read(conn, id)? {
        return Ok(Some(v));
    }
    let old: Option<String> = conn
        .query_row("SELECT document FROM projects WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(match old {
        Some(s) => Some(serde_json::from_str(&s)?),
        None => None,
    })
}

/// Versión 6 → 7 de la base: parte cada proyecto y comprueba que unido abre idéntico. Un
/// proyecto que hoy no abre se deja como estaba (su documento sigue en su columna); uno que
/// abre pero no vuelve igual detiene todo y la transacción se revierte.
pub(crate) fn migrate_all(conn: &Connection) -> Result<(), DbError> {
    let rows: Vec<(String, String)> = conn
        .prepare("SELECT id, document FROM projects")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    for (id, doc) in rows {
        let Ok(original) = brew_store::from_str(&doc) else {
            continue;
        };
        write(conn, &id, &original)?;
        let joined = read(conn, &id)?.unwrap_or_default();
        let same = serde_json::to_value(&original)? == joined
            && brew_store::from_value(joined).ok().as_ref() == Some(&original);
        if !same {
            return Err(DbError::Invalid(format!(
                "el proyecto «{id}» no vuelve igual al partirlo: no se migró la base"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
