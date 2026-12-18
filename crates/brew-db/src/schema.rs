//! Migraciones de la base. La versión vive en `PRAGMA user_version`; cada entrada de
//! `MIGRATIONS` lleva de la versión `n` a la `n + 1` y se aplica en una transacción.

use rusqlite::Connection;

use crate::error::DbError;

const MIGRATIONS: &[&str] = &[
    // 0 → 1: proyectos y plantillas como documento (.brew.json actual) y bitácora aparte.
    "CREATE TABLE projects (
        id        TEXT PRIMARY KEY,
        name      TEXT NOT NULL,
        kind      TEXT NOT NULL DEFAULT '',
        template  TEXT,
        archived  INTEGER NOT NULL DEFAULT 0,
        created   TEXT NOT NULL DEFAULT (datetime('now')),
        updated   TEXT NOT NULL DEFAULT (datetime('now')),
        document  TEXT NOT NULL
    );
    CREATE TABLE templates (
        id          TEXT PRIMARY KEY,
        name        TEXT NOT NULL,
        kind        TEXT NOT NULL DEFAULT '',
        description TEXT NOT NULL DEFAULT '',
        builtin     INTEGER NOT NULL DEFAULT 0,
        document    TEXT NOT NULL
    );
    CREATE TABLE events (
        id         INTEGER PRIMARY KEY AUTOINCREMENT,
        project_id TEXT NOT NULL REFERENCES projects(id),
        -- Orden dentro de la sesión de la planta; cada vez que se abre el proyecto vuelve a 0.
        seq        INTEGER NOT NULL,
        source_id  TEXT NOT NULL,
        user_id    TEXT,
        sim_time_s REAL NOT NULL,
        wall_time  TEXT NOT NULL,
        severity   TEXT NOT NULL,
        message    TEXT NOT NULL,
        kind       TEXT NOT NULL
    );
    CREATE INDEX events_source ON events(project_id, source_id);
    CREATE INDEX events_time ON events(project_id, sim_time_s);
    CREATE INDEX events_severity ON events(project_id, severity);
    CREATE TRIGGER events_no_update BEFORE UPDATE ON events
        BEGIN SELECT RAISE(ABORT, 'la bitácora solo admite agregar'); END;
    CREATE TRIGGER events_no_delete BEFORE DELETE ON events
        BEGIN SELECT RAISE(ABORT, 'la bitácora solo admite agregar'); END;",
    // 1 → 2: la bitácora se borra solo junto con su proyecto (cuando el proyecto ya no está).
    "DROP TRIGGER events_no_delete;
    CREATE TRIGGER events_no_delete BEFORE DELETE ON events
        WHEN EXISTS (SELECT 1 FROM projects WHERE id = OLD.project_id)
        BEGIN SELECT RAISE(ABORT, 'la bitácora solo admite agregar'); END;",
];

pub(crate) fn migrate(conn: &mut Connection) -> Result<(), DbError> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version > MIGRATIONS.len() as i64 {
        return Err(DbError::FutureSchema(version));
    }
    for (n, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", n as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_once_and_refuses_a_newer_base() -> Result<(), DbError> {
        let mut conn = Connection::open_in_memory()?;
        migrate(&mut conn)?;
        migrate(&mut conn)?;
        let v: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        assert_eq!(v, MIGRATIONS.len() as i64);
        conn.pragma_update(None, "user_version", 99)?;
        assert!(matches!(migrate(&mut conn), Err(DbError::FutureSchema(99))));
        Ok(())
    }
}
