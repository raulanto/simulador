//! El reporte de estadísticas (ADR 0008) como se guarda al cerrar una corrida.

use brew_core::cost::CostReport;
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
    serde_json::to_string(&lines(r)).unwrap_or_else(|_| "[]".into())
}

/// El reporte con el de costos (ADR 0011) como filas «Costos» con clave `costo/…`, para
/// comparar corridas en el Historial.
pub fn report_with_costs_json(r: &Report, c: &CostReport) -> String {
    let mut all = lines(r);
    all.extend(
        c.figures()
            .into_iter()
            .map(|(key, label, value)| ReportLine {
                category: "Costos".into(),
                subject: c.currency.code.clone(),
                unit: if key == "ocioso_pct" {
                    "%".into()
                } else {
                    c.currency.code.clone()
                },
                metric: label,
                key: format!("costo/{key}"),
                value,
            }),
    );
    serde_json::to_string(&all).unwrap_or_else(|_| "[]".into())
}

fn lines(r: &Report) -> Vec<ReportLine> {
    r.rows
        .iter()
        .map(|x| ReportLine {
            category: x.category.label().into(),
            subject: x.subject.clone(),
            metric: x.metric.into(),
            key: x.key.clone(),
            value: x.value,
            unit: x.unit.into(),
        })
        .collect()
}

pub(crate) fn parse(json: Option<String>) -> Vec<ReportLine> {
    json.and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}
