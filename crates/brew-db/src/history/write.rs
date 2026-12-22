//! Escribir lotes del historial dentro de una transacción.

use rusqlite::{Transaction, params};

use super::{Aggregate, Batch};
use crate::error::DbError;

fn aggregates(
    tx: &Transaction,
    table: &str,
    run_id: &str,
    project_id: &str,
    rows: &[Aggregate],
) -> Result<(), DbError> {
    let mut q = tx.prepare_cached(&format!(
        "INSERT INTO {table} (run_id, project_id, tag, t_s, ts_ms, min, max, avg, last, n)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"
    ))?;
    for a in rows {
        q.execute(params![
            run_id, project_id, a.tag, a.t_s, a.ts_ms, a.min, a.max, a.avg, a.last, a.n
        ])?;
    }
    Ok(())
}

pub(crate) fn write(tx: &Transaction, b: &Batch) -> Result<(), DbError> {
    match b {
        Batch::Begin(i) => {
            tx.execute(
                "INSERT OR IGNORE INTO runs (id, project_id, kind, scenario, experiment_id,
                 experiment_run_id, replica, seed, started_ms, engine, schema)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    i.id,
                    i.project_id,
                    i.kind.code(),
                    i.scenario,
                    i.experiment_id,
                    i.experiment_run_id,
                    i.replica,
                    i.seed as i64,
                    i.started_ms,
                    i.engine,
                    i.schema
                ],
            )?;
        }
        Batch::Samples {
            run_id,
            project_id,
            rows,
        } => {
            let mut q = tx.prepare_cached(
                "INSERT INTO samples (run_id, project_id, tag, t_s, ts_ms, value, quality)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for s in rows {
                let v = s.value.is_finite().then_some(s.value);
                q.execute(params![
                    run_id, project_id, s.tag, s.t_s, s.ts_ms, v, s.quality
                ])?;
            }
        }
        Batch::Aggregates {
            run_id,
            project_id,
            hour,
            rows,
        } => {
            let table = if *hour {
                "samples_hour"
            } else {
                "samples_minute"
            };
            aggregates(tx, table, run_id, project_id, rows)?;
        }
        Batch::States { run_id, rows } => {
            let mut q = tx.prepare_cached(
                "INSERT INTO state_changes (run_id, t_s, ts_ms, source, state)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for s in rows {
                q.execute(params![run_id, s.t_s, s.ts_ms, s.source, s.state])?;
            }
        }
        Batch::Events { run_id, rows } => {
            let mut q = tx.prepare_cached(
                "INSERT INTO run_events (run_id, seq, t_s, ts_ms, source, severity, message, alarm)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for e in rows {
                q.execute(params![
                    run_id,
                    e.seq as i64,
                    e.t_s,
                    e.ts_ms,
                    e.source,
                    e.severity,
                    e.message,
                    e.alarm
                ])?;
            }
        }
        Batch::Close {
            run_id,
            ended_ms,
            sim_s,
            report,
        } => {
            tx.execute(
                "UPDATE runs SET ended_ms = ?2, sim_s = ?3, report = COALESCE(?4, report)
                 WHERE id = ?1",
                params![run_id, ended_ms, sim_s, report],
            )?;
        }
    }
    Ok(())
}

impl crate::Workspace {
    /// Escribe los lotes en una sola transacción (sin hilo aparte: pruebas y la consola).
    pub fn write_history(&mut self, batches: &[Batch]) -> Result<(), DbError> {
        let tx = self.conn.transaction()?;
        for b in batches {
            write(&tx, b)?;
        }
        tx.commit()?;
        Ok(())
    }
}
