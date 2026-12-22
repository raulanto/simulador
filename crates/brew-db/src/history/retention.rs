//! Retención: borra el detalle y los agregados vencidos de las corridas interactivas. Las
//! réplicas de experimentos y sus corridas no vencen.

use brew_core::history::HistorySettings;
use rusqlite::params;

use crate::error::DbError;
use crate::workspace::Workspace;

const DAY_MS: i64 = 86_400_000;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Purged {
    pub samples: usize,
    pub minutes: usize,
    pub hours: usize,
}

impl Workspace {
    pub fn purge(
        &mut self,
        project_id: &str,
        s: &HistorySettings,
        now_ms: i64,
    ) -> Result<Purged, DbError> {
        let tx = self.conn.transaction()?;
        let mut out = Purged::default();
        for (table, days, n) in [
            ("samples", s.detail_days, &mut out.samples),
            ("samples_minute", s.minute_days, &mut out.minutes),
            ("samples_hour", s.hour_days, &mut out.hours),
        ] {
            if days == 0 {
                continue;
            }
            *n = tx.execute(
                &format!(
                    "DELETE FROM {table} WHERE project_id = ?1 AND ts_ms < ?2 AND run_id IN
                     (SELECT id FROM runs WHERE project_id = ?1 AND kind = 'interactiva')"
                ),
                params![project_id, now_ms - i64::from(days) * DAY_MS],
            )?;
        }
        tx.commit()?;
        Ok(out)
    }
}
