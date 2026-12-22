//! Historial de corridas en la base (ADR 0009): qué se escribe (`write.rs`), el escritor en
//! un hilo aparte (`writer.rs`), lo que se lee (`read.rs`), la retención (`retention.rs`), las
//! corridas de experimentos (`experiments.rs`) y la exportación a CSV (`csv.rs`).

mod csv;
mod experiments;
mod read;
mod report;
mod retention;
mod write;
mod writer;

pub use read::{RunFilter, Trend};
pub use report::{ReportLine, report_json, report_with_costs_json};
pub use retention::Purged;
pub use writer::Historian;

pub(crate) use experiments::record_all;

use rusqlite::Transaction;

use crate::error::DbError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunKind {
    Interactive,
    Experiment,
}

impl RunKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Interactive => "interactiva",
            Self::Experiment => "experimento",
        }
    }

    pub fn from_code(s: &str) -> Self {
        if s == "experimento" {
            Self::Experiment
        } else {
            Self::Interactive
        }
    }
}

/// Lo que se sabe de una corrida al empezar.
#[derive(Debug, Clone, PartialEq)]
pub struct RunInfo {
    pub id: String,
    pub project_id: String,
    pub kind: RunKind,
    /// Nombre del escenario: el experimento, o «Interactiva».
    pub scenario: String,
    pub experiment_id: Option<String>,
    pub experiment_run_id: Option<String>,
    pub replica: Option<u32>,
    pub seed: u64,
    pub started_ms: i64,
    /// Versión del programa y del esquema del proyecto con que se corrió.
    pub engine: String,
    pub schema: u32,
}

/// Una corrida guardada.
#[derive(Debug, Clone, PartialEq)]
pub struct RunRow {
    pub info: RunInfo,
    pub ended_ms: Option<i64>,
    pub sim_s: f64,
    /// Reporte de estadísticas al cierre (`report_json`).
    pub report: Vec<ReportLine>,
    /// Valores de la réplica por variable, con su etiqueta.
    pub values: Vec<(String, Option<f64>)>,
    /// Quedó abierta por un cierre inesperado y se cerró al volver a abrir.
    pub interrupted: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub tag: String,
    pub t_s: f64,
    pub ts_ms: i64,
    pub value: f64,
    /// Estado NE 107 (OK, F, C, S, M).
    pub quality: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Aggregate {
    pub tag: String,
    pub t_s: f64,
    pub ts_ms: i64,
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    pub last: f64,
    pub n: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StateChange {
    pub t_s: f64,
    pub ts_ms: i64,
    pub source: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RunEvent {
    pub seq: u64,
    pub t_s: f64,
    pub ts_ms: i64,
    pub source: String,
    pub severity: String,
    pub message: String,
    /// Transición de una alarma (ISA-18.2).
    pub alarm: bool,
}

/// Una escritura del historial; el escritor junta varias en una transacción.
#[derive(Debug, Clone, PartialEq)]
pub enum Batch {
    Begin(RunInfo),
    Samples {
        run_id: String,
        project_id: String,
        rows: Vec<Sample>,
    },
    /// Agregados por minuto (`hour = false`) o por hora.
    Aggregates {
        run_id: String,
        project_id: String,
        hour: bool,
        rows: Vec<Aggregate>,
    },
    States {
        run_id: String,
        rows: Vec<StateChange>,
    },
    Events {
        run_id: String,
        rows: Vec<RunEvent>,
    },
    Close {
        run_id: String,
        ended_ms: i64,
        sim_s: f64,
        report: Option<String>,
    },
}

const TABLES: [&str; 6] = [
    "samples",
    "samples_minute",
    "samples_hour",
    "state_changes",
    "run_events",
    "runs",
];

/// Borra el historial de un proyecto que ya no está.
pub(crate) fn drop_project(tx: &Transaction, id: &str) -> Result<(), DbError> {
    for t in TABLES {
        let sql = if matches!(t, "state_changes" | "run_events") {
            format!("DELETE FROM {t} WHERE run_id IN (SELECT id FROM runs WHERE project_id = ?1)")
        } else {
            format!("DELETE FROM {t} WHERE project_id = ?1")
        };
        tx.execute(&sql, [id])?;
    }
    tx.execute("DELETE FROM experiment_runs WHERE project_id = ?1", [id])?;
    Ok(())
}
