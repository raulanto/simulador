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
    // 2 → 3 (ADR 0005): tablas propias de almacenes, ubicaciones, lotes, movimientos, lotes de
    // producción, roles y usuarios. El documento sigue siendo la fuente de verdad; estas tablas
    // se rehacen al guardar (`tables.rs`), salvo los movimientos, que solo se agregan.
    "CREATE TABLE warehouses (
        project_id TEXT NOT NULL,
        id         TEXT NOT NULL,
        code       TEXT NOT NULL,
        name       TEXT NOT NULL,
        kind       TEXT NOT NULL,
        PRIMARY KEY (project_id, id)
    );
    CREATE TABLE locations (
        project_id   TEXT NOT NULL,
        id           TEXT NOT NULL,
        warehouse_id TEXT NOT NULL,
        parent_id    TEXT,
        code         TEXT NOT NULL,
        name         TEXT NOT NULL,
        path         TEXT NOT NULL,
        capacity     REAL,
        min_c        REAL,
        max_c        REAL,
        PRIMARY KEY (project_id, id)
    );
    CREATE TABLE lots (
        project_id   TEXT NOT NULL,
        id           TEXT NOT NULL,
        material_id  TEXT NOT NULL,
        supplier_id  TEXT NOT NULL,
        supplier_lot TEXT NOT NULL,
        document     TEXT NOT NULL,
        expires      TEXT,
        status       TEXT NOT NULL,
        location_id  TEXT,
        on_hand      REAL NOT NULL,
        available    REAL NOT NULL,
        received_by  TEXT NOT NULL,
        received_at  TEXT NOT NULL,
        PRIMARY KEY (project_id, id)
    );
    CREATE INDEX lots_material ON lots(project_id, material_id);
    CREATE TABLE movements (
        project_id TEXT NOT NULL,
        seq        INTEGER NOT NULL,
        kind       TEXT NOT NULL,
        lot_id     TEXT NOT NULL,
        quantity   REAL NOT NULL,
        batch_id   TEXT,
        stage      INTEGER,
        to_location TEXT,
        reason     TEXT NOT NULL,
        user_id    TEXT NOT NULL,
        wall_time  TEXT NOT NULL,
        sim_time_s REAL NOT NULL,
        PRIMARY KEY (project_id, seq)
    );
    CREATE INDEX movements_lot ON movements(project_id, lot_id);
    CREATE TRIGGER movements_no_update BEFORE UPDATE ON movements
        BEGIN SELECT RAISE(ABORT, 'los movimientos no se editan'); END;
    CREATE TRIGGER movements_no_delete BEFORE DELETE ON movements
        WHEN EXISTS (SELECT 1 FROM projects WHERE id = OLD.project_id)
        BEGIN SELECT RAISE(ABORT, 'los movimientos no se borran'); END;
    CREATE TABLE batches (
        project_id TEXT NOT NULL,
        id         TEXT NOT NULL,
        code       TEXT NOT NULL,
        recipe_id  TEXT NOT NULL,
        status     TEXT NOT NULL,
        created_by TEXT NOT NULL,
        created_at TEXT NOT NULL,
        PRIMARY KEY (project_id, id)
    );
    CREATE TABLE roles (
        project_id  TEXT NOT NULL,
        id          TEXT NOT NULL,
        name        TEXT NOT NULL,
        permissions TEXT NOT NULL,
        PRIMARY KEY (project_id, id)
    );
    CREATE TABLE users (
        project_id TEXT NOT NULL,
        id         TEXT NOT NULL,
        name       TEXT NOT NULL,
        role_id    TEXT NOT NULL,
        PRIMARY KEY (project_id, id)
    );",
    // 4: estado de la interfaz (paneles, capas y encuadre por proyecto).
    "CREATE TABLE ui_state (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );",
    // 4 → 5 (ADR 0009): historial. Corridas interactivas y réplicas de experimentos, lecturas
    // reducidas por tag con sus agregados por minuto y hora, cambios de estado, eventos y
    // alarmas, y las corridas de experimentos completas. Las marcas son ms UTC desde 1970.
    "CREATE TABLE runs (
        id                TEXT PRIMARY KEY,
        project_id        TEXT NOT NULL,
        kind              TEXT NOT NULL,
        scenario          TEXT NOT NULL DEFAULT '',
        experiment_id     TEXT,
        experiment_run_id TEXT,
        replica           INTEGER,
        seed              INTEGER NOT NULL,
        started_ms        INTEGER NOT NULL,
        ended_ms          INTEGER,
        sim_s             REAL NOT NULL DEFAULT 0,
        engine            TEXT NOT NULL,
        schema            INTEGER NOT NULL,
        report            TEXT,
        vals              TEXT
    );
    CREATE INDEX runs_project ON runs(project_id, started_ms);
    CREATE TABLE samples (
        run_id     TEXT NOT NULL,
        project_id TEXT NOT NULL,
        tag        TEXT NOT NULL,
        t_s        REAL NOT NULL,
        ts_ms      INTEGER NOT NULL,
        value      REAL,
        quality    TEXT NOT NULL
    );
    CREATE INDEX samples_run ON samples(run_id, tag, t_s);
    CREATE INDEX samples_time ON samples(project_id, tag, ts_ms);
    CREATE TABLE samples_minute (
        run_id TEXT NOT NULL, project_id TEXT NOT NULL, tag TEXT NOT NULL,
        t_s REAL NOT NULL, ts_ms INTEGER NOT NULL,
        min REAL NOT NULL, max REAL NOT NULL, avg REAL NOT NULL, last REAL NOT NULL, n INTEGER NOT NULL
    );
    CREATE INDEX samples_minute_run ON samples_minute(run_id, tag, t_s);
    CREATE INDEX samples_minute_time ON samples_minute(project_id, tag, ts_ms);
    CREATE TABLE samples_hour (
        run_id TEXT NOT NULL, project_id TEXT NOT NULL, tag TEXT NOT NULL,
        t_s REAL NOT NULL, ts_ms INTEGER NOT NULL,
        min REAL NOT NULL, max REAL NOT NULL, avg REAL NOT NULL, last REAL NOT NULL, n INTEGER NOT NULL
    );
    CREATE INDEX samples_hour_run ON samples_hour(run_id, tag, t_s);
    CREATE INDEX samples_hour_time ON samples_hour(project_id, tag, ts_ms);
    CREATE TABLE state_changes (
        run_id TEXT NOT NULL, t_s REAL NOT NULL, ts_ms INTEGER NOT NULL,
        source TEXT NOT NULL, state TEXT NOT NULL
    );
    CREATE INDEX state_changes_run ON state_changes(run_id, t_s);
    CREATE TABLE run_events (
        run_id TEXT NOT NULL, seq INTEGER NOT NULL, t_s REAL NOT NULL, ts_ms INTEGER NOT NULL,
        source TEXT NOT NULL, severity TEXT NOT NULL, message TEXT NOT NULL, alarm INTEGER NOT NULL
    );
    CREATE INDEX run_events_run ON run_events(run_id, t_s);
    CREATE TABLE experiment_runs (
        project_id    TEXT NOT NULL,
        id            TEXT NOT NULL,
        experiment_id TEXT NOT NULL,
        at_ms         INTEGER NOT NULL,
        document      TEXT NOT NULL,
        PRIMARY KEY (project_id, id)
    );
    CREATE TRIGGER samples_no_update BEFORE UPDATE ON samples
        BEGIN SELECT RAISE(ABORT, 'las lecturas guardadas no se editan'); END;
    CREATE TRIGGER run_events_no_update BEFORE UPDATE ON run_events
        BEGIN SELECT RAISE(ABORT, 'los eventos guardados no se editan'); END;
    CREATE TRIGGER experiment_runs_no_update BEFORE UPDATE ON experiment_runs
        BEGIN SELECT RAISE(ABORT, 'las corridas de experimentos no se editan'); END;
    CREATE TRIGGER experiment_runs_no_delete BEFORE DELETE ON experiment_runs
        WHEN EXISTS (SELECT 1 FROM projects WHERE id = OLD.project_id)
        BEGIN SELECT RAISE(ABORT, 'las corridas de experimentos no se borran'); END;",
    // 5 → 6: una corrida que quedó abierta por un cierre inesperado se marca interrumpida.
    "ALTER TABLE runs ADD COLUMN interrupted INTEGER NOT NULL DEFAULT 0;",
    // 6 → 7 (ADR 0017): el proyecto por partes; `parts::migrate_all` las llena en la misma
    // transacción. `projects.document` se conserva como estaba, de respaldo.
    "CREATE TABLE project_parts (
        project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        part       TEXT NOT NULL,
        content    TEXT NOT NULL,
        rev        INTEGER NOT NULL DEFAULT 1,
        updated    TEXT NOT NULL DEFAULT (datetime('now')),
        PRIMARY KEY (project_id, part)
    );",
];

/// Aplica lo que falte y devuelve la versión con la que estaba la base.
pub(crate) fn migrate(conn: &mut Connection) -> Result<i64, DbError> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version > MIGRATIONS.len() as i64 {
        return Err(DbError::FutureSchema(version));
    }
    for (n, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        if n as i64 + 1 == PARTS_SINCE {
            crate::parts::migrate_all(&tx)?;
        }
        tx.pragma_update(None, "user_version", n as i64 + 1)?;
        tx.commit()?;
    }
    Ok(version)
}

/// Versión desde la que el proyecto se guarda por partes (ADR 0017).
pub(crate) const PARTS_SINCE: i64 = 7;

/// Antes de partir los proyectos de una base que ya existía, una copia completa a un lado
/// (`VACUUM INTO`: SQLite la hace consistente, con lo que haya en el WAL). Devuelve su ruta.
pub(crate) fn backup_before_parts(
    conn: &Connection,
    path: &std::path::Path,
) -> Result<Option<std::path::PathBuf>, DbError> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version == 0 || version >= PARTS_SINCE {
        return Ok(None);
    }
    let stamp: String =
        conn.query_row("SELECT strftime('%Y%m%d-%H%M%S', 'now')", [], |r| r.get(0))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("workspace");
    let copy = path.with_file_name(format!("{stem}-respaldo-v{version}-{stamp}.db"));
    conn.execute("VACUUM INTO ?1", [copy.to_string_lossy()])?;
    Ok(Some(copy))
}

/// Versión desde la que existen las tablas propias (`tables.rs`).
pub(crate) const TABLES_SINCE: i64 = 3;

/// Versión desde la que existe el historial (ADR 0009).
pub(crate) const HISTORY_SINCE: i64 = 5;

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
