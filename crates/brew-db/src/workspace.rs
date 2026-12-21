//! La base del espacio de trabajo: abrirla, migrarla y sembrarla al primer arranque.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::DbError;

pub struct Workspace {
    pub(crate) conn: Connection,
}

/// `BREW_DB` si está definida; si no, `%APPDATA%\brew-sim\workspace.db` (o `~/.local/share`).
pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("BREW_DB") {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("brew-sim").join("workspace.db")
}

impl Workspace {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        if let Some(dir) = path.as_ref().parent() {
            std::fs::create_dir_all(dir).map_err(brew_store::StoreError::from)?;
        }
        Self::ready(Connection::open(path)?)
    }

    pub fn in_memory() -> Result<Self, DbError> {
        Self::ready(Connection::open_in_memory()?)
    }

    fn ready(mut conn: Connection) -> Result<Self, DbError> {
        conn.pragma_update(None, "foreign_keys", true)?;
        let was = crate::schema::migrate(&mut conn)?;
        let mut ws = Self { conn };
        if was < crate::schema::TABLES_SINCE {
            ws.resync_all()?;
        }
        ws.seed()?;
        Ok(ws)
    }

    /// Al primer arranque: las plantillas base y la cervecería como proyecto.
    fn seed(&mut self) -> Result<(), DbError> {
        if self.templates()?.is_empty() {
            for t in crate::BUILTIN {
                self.put_template(t.id, t.name, t.kind, t.description, true, &t.project()?)?;
            }
        }
        if self.projects(true)?.is_empty() {
            self.create_from_template("cerveceria-herms", "Cervecería casera HERMS")?;
        }
        Ok(())
    }
}
