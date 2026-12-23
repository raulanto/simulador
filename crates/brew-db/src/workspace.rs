//! La base del espacio de trabajo: abrirla, migrarla y sembrarla al primer arranque.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::DbError;

pub struct Workspace {
    pub(crate) conn: Connection,
    /// Archivo de la base; `None` en memoria (sin escritor del historial).
    path: Option<PathBuf>,
    /// Copia de la base hecha antes de migrarla al guardado por partes, si se hizo al abrir.
    pub backup: Option<PathBuf>,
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
        let conn = Connection::open(&path)?;
        let backup = crate::schema::backup_before_parts(&conn, path.as_ref())?;
        let mut ws = Self::ready(conn)?;
        ws.path = Some(path.as_ref().to_path_buf());
        ws.backup = backup;
        Ok(ws)
    }

    pub fn in_memory() -> Result<Self, DbError> {
        Self::ready(Connection::open_in_memory()?)
    }

    /// Archivo de la base, para abrir el escritor del historial.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    fn ready(mut conn: Connection) -> Result<Self, DbError> {
        conn.pragma_update(None, "foreign_keys", true)?;
        // WAL: el escritor del historial y la ventana usan la base a la vez (ADR 0009).
        let _: String = conn.pragma_update_and_check(None, "journal_mode", "WAL", |r| r.get(0))?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        let was = crate::schema::migrate(&mut conn)?;
        let mut ws = Self {
            conn,
            path: None,
            backup: None,
        };
        if was < crate::schema::TABLES_SINCE {
            ws.resync_all()?;
        }
        if was > 0 && was < crate::schema::HISTORY_SINCE {
            ws.link_experiment_runs()?;
        }
        ws.seed()?;
        Ok(ws)
    }

    /// Al primer arranque: las plantillas base y la cervecería como proyecto. Una plantilla
    /// de fábrica nueva (de una versión posterior) se agrega a una base que ya existía.
    fn seed(&mut self) -> Result<(), DbError> {
        let have: Vec<String> = self.templates()?.into_iter().map(|t| t.id).collect();
        for t in crate::BUILTIN
            .iter()
            .filter(|t| !have.iter().any(|h| h == t.id))
        {
            self.put_template(t.id, t.name, t.kind, t.description, true, &t.project()?)?;
        }
        if self.projects(true)?.is_empty() {
            self.create_from_template("cerveceria-herms", "Cervecería casera HERMS")?;
        }
        Ok(())
    }
}
