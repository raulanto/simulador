//! Bitácora de eventos en la base: solo se agrega (los disparadores rechazan cambios y borrados).

use brew_core::{ElementId, Event};
use rusqlite::params;

use crate::error::DbError;
use crate::workspace::Workspace;

fn text<T: serde::Serialize>(v: &T) -> Result<String, DbError> {
    Ok(match serde_json::to_value(v)? {
        serde_json::Value::String(s) => s,
        other => other.to_string(),
    })
}

impl Workspace {
    /// Agrega los eventos al final de la bitácora del proyecto. Quien llama lleva la cuenta de lo
    /// ya guardado (la app, por `seq` de la sesión) para no repetir.
    pub fn append_events(&mut self, project_id: &str, events: &[Event]) -> Result<usize, DbError> {
        let tx = self.conn.transaction()?;
        let mut added = 0;
        {
            let mut q = tx.prepare(
                "INSERT INTO events
                 (project_id, seq, source_id, user_id, sim_time_s, wall_time, severity, message, kind)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            for e in events {
                added += q.execute(params![
                    project_id,
                    e.seq as i64,
                    e.source_id.0,
                    e.user_id.as_ref().map(|u| u.0.clone()),
                    e.sim_time_s,
                    text(&e.wall_time)?,
                    text(&e.severity)?,
                    e.message(),
                    serde_json::to_string(&e.kind)?,
                ])?;
            }
        }
        tx.commit()?;
        Ok(added)
    }

    /// Mensajes de la bitácora de un elemento, en orden.
    pub fn messages_of(
        &self,
        project_id: &str,
        source: &ElementId,
    ) -> Result<Vec<String>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT message FROM events WHERE project_id = ?1 AND source_id = ?2 ORDER BY id",
        )?;
        let rows = q.query_map(params![project_id, source.0], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logged_events_cannot_be_changed_or_deleted() -> Result<(), DbError> {
        let ws = Workspace::in_memory()?;
        let id = ws.projects(false)?[0].id.clone();
        ws.conn.execute(
            "INSERT INTO events (project_id, seq, source_id, sim_time_s, wall_time, severity, message, kind)
             VALUES (?1, 0, 'x', 0, '', 'Info', 'hola', '{}')",
            [&id],
        )?;
        assert!(
            ws.conn
                .execute("UPDATE events SET message = 'otro'", [])
                .is_err()
        );
        assert!(ws.conn.execute("DELETE FROM events", []).is_err());
        Ok(())
    }
}
