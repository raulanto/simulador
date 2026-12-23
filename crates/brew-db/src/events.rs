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

    /// Número de fila del evento `seq` de la sesión en curso (la fila más nueva con ese `seq`:
    /// cada sesión vuelve a contar desde 0).
    pub fn event_row(&self, project_id: &str, seq: u64) -> Result<Option<i64>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT id FROM events WHERE project_id = ?1 AND seq = ?2 ORDER BY id DESC LIMIT 1",
        )?;
        let mut rows = q.query_map(params![project_id, seq as i64], |r| r.get(0))?;
        Ok(rows.next().transpose()?)
    }

    /// Hasta `limit` eventos anteriores a la fila `before`, del más viejo al más nuevo, con su
    /// número de fila (para pedir la página siguiente). Un `kind` que ya no se lee se salta.
    pub fn events_before(
        &self,
        project_id: &str,
        before: i64,
        limit: usize,
    ) -> Result<Vec<(i64, Event)>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT id, seq, source_id, user_id, sim_time_s, wall_time, severity, kind
             FROM events WHERE project_id = ?1 AND id < ?2 ORDER BY id DESC LIMIT ?3",
        )?;
        let rows = q.query_map(params![project_id, before, limit as i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, f64>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, seq, source, user, sim, wall, severity, kind) = row?;
            let value = |t: String| serde_json::Value::String(t);
            let (Ok(wall_time), Ok(severity), Ok(kind)) = (
                serde_json::from_value(value(wall)),
                serde_json::from_value(value(severity)),
                serde_json::from_str(&kind),
            ) else {
                continue;
            };
            out.push((
                id,
                Event {
                    seq: seq.max(0) as u64,
                    source_id: ElementId::new(source),
                    user_id: user.map(brew_core::UserId),
                    sim_time_s: sim,
                    wall_time,
                    severity,
                    kind,
                },
            ));
        }
        out.reverse();
        Ok(out)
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
    fn old_events_come_back_in_pages() -> Result<(), DbError> {
        let mut ws = Workspace::in_memory()?;
        let id = ws.projects(false)?[0].id.clone();
        let event = |seq: u64| Event {
            seq,
            source_id: ElementId::new("TT-101"),
            user_id: None,
            sim_time_s: seq as f64,
            wall_time: jiff::Timestamp::UNIX_EPOCH,
            severity: brew_core::Severity::Warning,
            kind: brew_core::EventKind::EmergencyStop,
        };
        let all: Vec<Event> = (0..10).map(event).collect();
        ws.append_events(&id, &all)?;
        let Some(row) = ws.event_row(&id, 7)? else {
            panic!("sin fila")
        };
        let page = ws.events_before(&id, row, 3)?;
        assert_eq!(
            page.iter().map(|(_, e)| e.seq).collect::<Vec<_>>(),
            [4, 5, 6]
        );
        assert_eq!(page[0].1, all[4]);
        let next = ws.events_before(&id, page[0].0, 100)?;
        assert_eq!(next.len(), 4);
        Ok(())
    }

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
