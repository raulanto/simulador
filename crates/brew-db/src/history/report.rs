//! El reporte de estadísticas (ADR 0008) como se guarda al cerrar una corrida.

use brew_core::stats::Report;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportLine {
    pub category: String,
    pub subject: String,
    pub metric: String,
    pub key: String,
    pub value: f64,
    pub unit: String,
}

/// El reporte en JSON, una línea por fila.
pub fn report_json(r: &Report) -> String {
    let lines: Vec<ReportLine> = r
        .rows
        .iter()
        .map(|x| ReportLine {
            category: x.category.label().into(),
            subject: x.subject.clone(),
            metric: x.metric.into(),
            key: x.key.clone(),
            value: x.value,
            unit: x.unit.into(),
        })
        .collect();
    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".into())
}

pub(crate) fn parse(json: Option<String>) -> Vec<ReportLine> {
    json.and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}
