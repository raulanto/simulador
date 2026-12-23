//! Respaldos de la base a pedido, desde la configuración de la aplicación: una copia
//! consistente a un lado (`VACUUM INTO`) y la lista de las que hay en la carpeta.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::Workspace;
use crate::error::DbError;

/// Versión de la base que esta app escribe.
pub fn db_version() -> i64 {
    crate::schema::MIGRATIONS.len() as i64
}

/// Copia `conn` junto a `path` como `<nombre>-respaldo-<marca>-FECHA.db`.
pub(crate) fn copy_beside(conn: &Connection, path: &Path, mark: &str) -> Result<PathBuf, DbError> {
    let stamp: String =
        conn.query_row("SELECT strftime('%Y%m%d-%H%M%S', 'now')", [], |r| r.get(0))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("workspace");
    let copy = path.with_file_name(format!("{stem}-respaldo-{mark}{stamp}.db"));
    conn.execute("VACUUM INTO ?1", [copy.to_string_lossy()])?;
    Ok(copy)
}

impl Workspace {
    /// Respalda la base ahora. Una base en memoria no tiene dónde.
    pub fn backup_now(&self) -> Result<PathBuf, DbError> {
        let path = self
            .path()
            .ok_or_else(|| DbError::Invalid("la base está en memoria: no hay carpeta".into()))?;
        copy_beside(&self.conn, path, "")
    }

    /// Respaldos junto a la base (los de antes de migrar y los hechos a pedido), del más
    /// nuevo al más viejo, con su tamaño en bytes.
    pub fn backups(&self) -> Vec<(PathBuf, u64)> {
        let Some(path) = self.path() else {
            return vec![];
        };
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("workspace");
        let prefix = format!("{stem}-respaldo-");
        let dir = path.parent().unwrap_or(Path::new("."));
        let mut out: Vec<(PathBuf, u64)> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.starts_with(&prefix) && name.ends_with(".db")
            })
            .map(|e| (e.path(), e.metadata().map_or(0, |m| m.len())))
            .collect();
        // La fecha va al final del nombre: ordenar por nombre al revés es del más nuevo.
        out.sort_by(|a, b| b.0.file_name().cmp(&a.0.file_name()));
        out
    }

    /// Tamaño del archivo de la base en bytes (sin el WAL).
    pub fn size(&self) -> u64 {
        self.path()
            .and_then(|p| std::fs::metadata(p).ok())
            .map_or(0, |m| m.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backs_up_now_and_lists_it_without_touching_projects() -> Result<(), DbError> {
        let dir = std::env::temp_dir().join(format!("brew-respaldo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ws = Workspace::open(dir.join("workspace.db"))?;
        let before = ws.projects(true)?.len();
        let copy = ws.backup_now()?;
        assert!(copy.exists());
        let list = ws.backups();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].0, copy);
        assert!(ws.size() > 0);
        assert_eq!(ws.projects(true)?.len(), before);
        // La copia abre y tiene los mismos proyectos.
        let other = Workspace::open(&copy)?;
        assert_eq!(other.projects(true)?.len(), before);
        drop((ws, other));
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn a_base_in_memory_has_no_backups() -> Result<(), DbError> {
        let ws = Workspace::in_memory()?;
        assert!(ws.backup_now().is_err());
        assert!(ws.backups().is_empty());
        assert!(db_version() >= 7);
        Ok(())
    }
}
