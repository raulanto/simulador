//! Leer el historial: corridas con filtros, tendencias (detalle, minuto u hora según el
//! tramo), eventos, estados y el tamaño de la base.

use rusqlite::{OptionalExtension, Row, params};

use super::{RunEvent, RunInfo, RunKind, RunRow, StateChange, report};
use crate::error::DbError;
use crate::workspace::Workspace;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunFilter {
    pub kind: Option<RunKind>,
    /// Solo las que empezaron desde esta marca (ms UTC).
    pub since_ms: Option<i64>,
    /// Solo las que empezaron antes de esta marca (ms UTC).
    pub until_ms: Option<i64>,
    pub scenario: Option<String>,
}

/// Una tendencia: puntos (x, valor) y de qué tabla salió.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trend {
    pub points: Vec<(f64, f64)>,
    /// «detalle», «minuto» u «hora».
    pub level: &'static str,
}

/// Qué tabla conviene para un tramo de `span_s` segundos.
fn level(span_s: f64) -> (&'static str, &'static str, &'static str) {
    if span_s <= 2.0 * 3600.0 {
        ("samples", "value", "detalle")
    } else if span_s <= 3.0 * 86_400.0 {
        ("samples_minute", "avg", "minuto")
    } else {
        ("samples_hour", "avg", "hora")
    }
}

const RUN_COLS: &str = "id, project_id, kind, scenario, experiment_id, experiment_run_id, replica,
    seed, started_ms, engine, schema, ended_ms, sim_s, report, vals, interrupted";

fn run_row(r: &Row) -> rusqlite::Result<RunRow> {
    let vals: Option<String> = r.get(14)?;
    let kind: String = r.get(2)?;
    Ok(RunRow {
        info: RunInfo {
            id: r.get(0)?,
            project_id: r.get(1)?,
            kind: RunKind::from_code(&kind),
            scenario: r.get(3)?,
            experiment_id: r.get(4)?,
            experiment_run_id: r.get(5)?,
            replica: r.get(6)?,
            seed: r.get::<_, i64>(7)? as u64,
            started_ms: r.get(8)?,
            engine: r.get(9)?,
            schema: r.get(10)?,
        },
        ended_ms: r.get(11)?,
        sim_s: r.get(12)?,
        report: report::parse(r.get(13)?),
        values: vals
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default(),
        interrupted: r.get::<_, i64>(15)? != 0,
    })
}

impl Workspace {
    /// Cierra las corridas interactivas que quedaron abiertas (la app se cerró sin cerrarlas):
    /// fin en la última marca escrita y marca de interrumpida. Llamarla antes de grabar.
    pub fn close_interrupted(&self, project_id: &str) -> Result<usize, DbError> {
        Ok(self.conn.execute(
            "UPDATE runs SET interrupted = 1, ended_ms = COALESCE(
                 (SELECT MAX(ts_ms) FROM samples WHERE run_id = runs.id),
                 (SELECT MAX(ts_ms) FROM samples_minute WHERE run_id = runs.id),
                 started_ms),
             sim_s = COALESCE((SELECT MAX(t_s) FROM samples WHERE run_id = runs.id), sim_s)
             WHERE project_id = ?1 AND ended_ms IS NULL AND kind = 'interactiva'",
            [project_id],
        )?)
    }

    /// Corridas del proyecto, la más reciente primero.
    pub fn runs(&self, project_id: &str, f: &RunFilter) -> Result<Vec<RunRow>, DbError> {
        let mut q = self.conn.prepare(&format!(
            "SELECT {RUN_COLS} FROM runs WHERE project_id = ?1
             AND (?2 IS NULL OR kind = ?2) AND (?3 IS NULL OR started_ms >= ?3)
             AND (?4 IS NULL OR scenario = ?4) AND (?5 IS NULL OR started_ms < ?5)
             ORDER BY started_ms DESC, id"
        ))?;
        let rows = q.query_map(
            params![
                project_id,
                f.kind.map(|k| k.code()),
                f.since_ms,
                f.scenario,
                f.until_ms
            ],
            run_row,
        )?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn run(&self, id: &str) -> Result<Option<RunRow>, DbError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {RUN_COLS} FROM runs WHERE id = ?1"),
                [id],
                run_row,
            )
            .optional()?)
    }

    /// Tags con lecturas en la corrida.
    pub fn run_tags(&self, run_id: &str) -> Result<Vec<String>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT tag FROM samples WHERE run_id = ?1 UNION SELECT tag FROM samples_minute
             WHERE run_id = ?1 ORDER BY 1",
        )?;
        let rows = q.query_map([run_id], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Tendencia de un tag en una corrida, de `from_s` a `to_s` (s simulados). Si el detalle
    /// ya venció, sale de los agregados.
    pub fn run_trend(
        &self,
        run_id: &str,
        tag: &str,
        from_s: f64,
        to_s: f64,
    ) -> Result<Trend, DbError> {
        let (mut table, mut col, mut name) = level(to_s - from_s);
        for _ in 0..3 {
            let mut q = self.conn.prepare_cached(&format!(
                "SELECT t_s, {col} FROM {table} WHERE run_id = ?1 AND tag = ?2
                 AND t_s >= ?3 AND t_s <= ?4 AND {col} IS NOT NULL ORDER BY t_s"
            ))?;
            let points: Vec<(f64, f64)> = q
                .query_map(params![run_id, tag, from_s, to_s], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?
                .collect::<Result<_, _>>()?;
            if !points.is_empty() || table == "samples_hour" {
                return Ok(Trend {
                    points,
                    level: name,
                });
            }
            (table, col, name) = if table == "samples" {
                ("samples_minute", "avg", "minuto")
            } else {
                ("samples_hour", "avg", "hora")
            };
        }
        Ok(Trend::default())
    }

    /// Tendencia de un tag del proyecto entre dos marcas (ms UTC), de todas las corridas; x en
    /// ms UTC.
    pub fn tag_trend(
        &self,
        project_id: &str,
        tag: &str,
        from_ms: i64,
        to_ms: i64,
    ) -> Result<Trend, DbError> {
        let (table, col, name) = level((to_ms - from_ms) as f64 / 1000.0);
        let mut q = self.conn.prepare_cached(&format!(
            "SELECT ts_ms, {col} FROM {table} WHERE project_id = ?1 AND tag = ?2
             AND ts_ms >= ?3 AND ts_ms <= ?4 AND {col} IS NOT NULL ORDER BY ts_ms"
        ))?;
        let points = q
            .query_map(params![project_id, tag, from_ms, to_ms], |r| {
                Ok((r.get::<_, i64>(0)? as f64, r.get(1)?))
            })?
            .collect::<Result<_, _>>()?;
        Ok(Trend {
            points,
            level: name,
        })
    }

    pub fn run_events(&self, run_id: &str) -> Result<Vec<RunEvent>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT seq, t_s, ts_ms, source, severity, message, alarm FROM run_events
             WHERE run_id = ?1 ORDER BY t_s, seq",
        )?;
        let rows = q.query_map([run_id], |r| {
            Ok(RunEvent {
                seq: r.get::<_, i64>(0)? as u64,
                t_s: r.get(1)?,
                ts_ms: r.get(2)?,
                source: r.get(3)?,
                severity: r.get(4)?,
                message: r.get(5)?,
                alarm: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn run_states(&self, run_id: &str) -> Result<Vec<StateChange>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT t_s, ts_ms, source, state FROM state_changes WHERE run_id = ?1 ORDER BY t_s",
        )?;
        let rows = q.query_map([run_id], |r| {
            Ok(StateChange {
                t_s: r.get(0)?,
                ts_ms: r.get(1)?,
                source: r.get(2)?,
                state: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Bytes que ocupa la base (páginas × tamaño de página).
    pub fn size_bytes(&self) -> Result<i64, DbError> {
        let pages: i64 = self
            .conn
            .pragma_query_value(None, "page_count", |r| r.get(0))?;
        let size: i64 = self
            .conn
            .pragma_query_value(None, "page_size", |r| r.get(0))?;
        Ok(pages * size)
    }
}
