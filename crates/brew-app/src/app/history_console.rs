//! Respuestas de la consola «historial …» (ADR 0009), leídas de la base.

use brew_core::console::HistoryRequest;
use brew_db::history::RunFilter;

use super::PlantWindow;

const DAY_MS: i64 = 86_400_000;

fn when(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.strftime("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}

impl PlantWindow {
    pub(super) fn history_answer(&mut self, r: HistoryRequest) -> Result<Vec<String>, String> {
        if let HistoryRequest::Export(run) = &r {
            let text = self.history_export(run);
            return Ok(vec![text]);
        }
        let Some(db) = &self.db else {
            return Err(
                "Este proyecto es un archivo suelto: guárdalo en la base para tener historial."
                    .into(),
            );
        };
        let ws = db.ws.borrow();
        let e = |e: brew_db::DbError| e.to_string();
        match r {
            HistoryRequest::Runs => {
                let runs = ws.runs(&db.project_id, &RunFilter::default()).map_err(e)?;
                let mut out = vec![format!("{} corridas guardadas.", runs.len())];
                out.extend(runs.iter().take(30).map(|r| {
                    format!(
                        "{} · {} · {} · {} · {:.0} s simulados{}",
                        r.info.id,
                        when(r.info.started_ms),
                        r.info.kind.code(),
                        r.info.scenario,
                        r.sim_s,
                        if r.ended_ms.is_none() {
                            " · abierta"
                        } else {
                            ""
                        }
                    )
                }));
                Ok(out)
            }
            HistoryRequest::Tag {
                tag,
                from_ms,
                to_ms,
            } => {
                let to = to_ms.unwrap_or_else(|| jiff::Timestamp::now().as_millisecond());
                let from = from_ms.unwrap_or(to - DAY_MS);
                let t = ws.tag_trend(&db.project_id, &tag, from, to).map_err(e)?;
                if t.points.is_empty() {
                    return Ok(vec![format!(
                        "{tag}: sin lecturas entre {} y {}.",
                        when(from),
                        when(to)
                    )]);
                }
                let values: Vec<f64> = t.points.iter().map(|p| p.1).collect();
                let s = brew_core::experiment::Summary::of(&values);
                let mut out = vec![format!(
                    "{tag}: {} puntos ({}) · mín {:.3} · máx {:.3} · media {:.3}",
                    values.len(),
                    t.level,
                    s.min,
                    s.max,
                    s.mean
                )];
                let step = (t.points.len() / 10).max(1);
                out.extend(
                    t.points
                        .iter()
                        .step_by(step)
                        .map(|(ms, v)| format!("  {} = {v:.3}", when(*ms as i64))),
                );
                Ok(out)
            }
            HistoryRequest::Export(_) => Ok(vec![]),
        }
    }
}
