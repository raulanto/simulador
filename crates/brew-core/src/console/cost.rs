//! «costos» resume el costo de la corrida y «costos lote B-0001» el de un lote (ADR 0011).

use super::{ConsoleError, Request};
use crate::Project;
use crate::cost::{CostReport, batch_cost, find_batch, run_cost};
use crate::plant::Plant;

pub(super) fn parse(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    match rest {
        [] => Ok(Request::Costs(None)),
        ["lote"] => Ok(Request::Costs(Some("lote".into()))),
        ["lote", code] => project
            .batches
            .iter()
            .find(|b| b.code.eq_ignore_ascii_case(code) || b.id.0 == *code)
            .map(|b| Request::Costs(Some(b.code.clone())))
            .ok_or_else(|| ConsoleError::Invalid((*code).into())),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

/// Total, por litro, ociosidad, desglose por concepto y lo que no se pudo calcular.
pub fn cost_answer(plant: &Plant, batch: Option<&str>) -> Vec<String> {
    let report = match batch {
        None => Some(run_cost(plant)),
        Some(code) => {
            let id = if code == "lote" {
                crate::cost::current_batch(plant)
            } else {
                find_batch(plant, code)
            };
            id.and_then(|id| batch_cost(plant, &id))
        }
    };
    let Some(r) = report else {
        return vec!["No hay lotes de producción".into()];
    };
    lines(&r)
}

fn lines(r: &CostReport) -> Vec<String> {
    let money = |v| r.currency.format(v);
    let mut out = vec![format!(
        "{}: {} en {:.2} h · {}",
        r.scope,
        money(r.total()),
        r.hours,
        match r.per_liter() {
            Some(l) => format!("{} por litro ({:.1} L)", money(l), r.liters),
            None => "sin litros todavía".into(),
        }
    )];
    if let Some(b) = r.per_bottle() {
        let case = r.per_case().map_or(String::new(), |c| {
            format!(" · {} por caja ({} cajas)", money(c), r.cases)
        });
        out.push(format!(
            "  {} por botella ({} botellas){case}",
            money(b),
            r.bottles
        ));
    }
    for (c, v) in r.by_concept() {
        out.push(format!("  {}: {}", c.label(), money(v)));
    }
    out.push(format!("  Ociosidad: {:.1} % del total", r.idle_pct()));
    if r.value_added + r.non_value_added > 0.0 {
        out.push(format!(
            "  VA {} · NVA {}",
            money(r.value_added),
            money(r.non_value_added)
        ));
    }
    out.extend(r.problems.iter().map(|p| format!("  Aviso: {p}")));
    out
}
