//! Corridas de experimentos (ADR 0007) en la base: la corrida completa como documento y una
//! fila por réplica en `runs`, con sus valores. Se enlazan al guardar el proyecto y al migrar
//! la base; las del documento se quedan donde están, así que no se pierde nada.

use brew_core::Project;
use brew_core::experiment::ExperimentRun;
use rusqlite::{Transaction, params};

use super::RunKind;
use crate::error::DbError;
use crate::workspace::Workspace;

pub(crate) fn record(
    tx: &Transaction,
    project_id: &str,
    p: &Project,
    r: &ExperimentRun,
) -> Result<(), DbError> {
    let schema = p.schema;
    let at = r.at.as_millisecond();
    let added = tx.execute(
        "INSERT OR IGNORE INTO experiment_runs (project_id, id, experiment_id, at_ms, document)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            project_id,
            r.id.0,
            r.experiment.id.0,
            at,
            serde_json::to_string(r)?
        ],
    )?;
    if added == 0 {
        return Ok(());
    }
    let labels: Vec<String> = r.experiment.responses.iter().map(|k| k.label(p)).collect();
    for (k, values) in r.values.iter().enumerate() {
        let vals: Vec<(&String, Option<f64>)> = labels.iter().zip(values.iter().copied()).collect();
        tx.execute(
            "INSERT OR IGNORE INTO runs (id, project_id, kind, scenario, experiment_id,
             experiment_run_id, replica, seed, started_ms, ended_ms, sim_s, engine, schema, vals)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, ?10, ?11, ?12, ?13)",
            params![
                format!("{}#{}", r.id.0, k + 1),
                project_id,
                RunKind::Experiment.code(),
                r.experiment.name,
                r.experiment.id.0,
                r.id.0,
                k as u32 + 1,
                r.seeds.get(k).copied().unwrap_or_default() as i64,
                at,
                r.experiment.duration_s,
                r.engine,
                schema,
                serde_json::to_string(&vals)?,
            ],
        )?;
    }
    Ok(())
}

pub(crate) fn record_all(tx: &Transaction, project_id: &str, p: &Project) -> Result<(), DbError> {
    for r in &p.experiments.runs {
        record(tx, project_id, p, r)?;
    }
    Ok(())
}

impl Workspace {
    /// Guarda una corrida recién hecha sin esperar a que se guarde el proyecto.
    pub fn record_experiment_run(
        &mut self,
        project_id: &str,
        p: &Project,
        r: &ExperimentRun,
    ) -> Result<(), DbError> {
        let tx = self.conn.transaction()?;
        record(&tx, project_id, p, r)?;
        tx.commit()?;
        Ok(())
    }

    /// Corridas de experimentos guardadas, la más reciente primero (más que las 20 del documento).
    pub fn experiment_runs(&self, project_id: &str) -> Result<Vec<ExperimentRun>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT document FROM experiment_runs WHERE project_id = ?1 ORDER BY at_ms DESC",
        )?;
        let docs = q.query_map([project_id], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for d in docs {
            out.push(serde_json::from_str(&d?)?);
        }
        Ok(out)
    }

    /// Al pasar a la versión 5: las corridas que ya estaban en los documentos.
    pub(crate) fn link_experiment_runs(&mut self) -> Result<(), DbError> {
        let ids: Vec<String> = self.projects(true)?.into_iter().map(|p| p.id).collect();
        for id in ids {
            let p = self.load(&id)?;
            let tx = self.conn.transaction()?;
            record_all(&tx, &id, &p)?;
            tx.commit()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrating_links_the_runs_already_in_the_documents() -> Result<(), DbError> {
        let mut ws = Workspace::in_memory()?;
        let id = ws.projects(false)?[0].id.clone();
        let mut p = ws.load(&id)?;
        let e = brew_core::experiment::Experiment::new(brew_core::ElementId::new("exp-1"), "A");
        p.experiments.record(ExperimentRun::new(
            brew_core::ElementId::new("cor-1"),
            e,
            jiff::Timestamp::UNIX_EPOCH,
            "v",
            vec![(0, vec![])],
            false,
        ));
        // Como estaba antes de la versión 5: el documento con la corrida y nada en las tablas.
        ws.conn.execute(
            "UPDATE projects SET document = ?2 WHERE id = ?1",
            params![id, brew_store::to_string(&p)?],
        )?;
        assert!(ws.experiment_runs(&id)?.is_empty());
        ws.link_experiment_runs()?;
        ws.link_experiment_runs()?;
        assert_eq!(ws.experiment_runs(&id)?.len(), 1);
        Ok(())
    }
}
