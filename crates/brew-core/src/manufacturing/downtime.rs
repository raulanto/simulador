//! Tiempo muerto con su causa y el Pareto de causas.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Cause {
    Failure,
    Maintenance,
    Setup,
    /// Falta de material (hambruna).
    Starved,
    /// Bloqueado aguas abajo.
    Blocked,
    NoOperator,
}

impl Cause {
    pub const ALL: [Self; 6] = [
        Self::Failure,
        Self::Maintenance,
        Self::Setup,
        Self::Starved,
        Self::Blocked,
        Self::NoOperator,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Failure => "Falla",
            Self::Maintenance => "Mantenimiento",
            Self::Setup => "Cambio de formato",
            Self::Starved => "Falta de material",
            Self::Blocked => "Bloqueado aguas abajo",
            Self::NoOperator => "Sin operador",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Failure => "falla",
            Self::Maintenance => "mantenimiento",
            Self::Setup => "cambio",
            Self::Starved => "hambruna",
            Self::Blocked => "bloqueo",
            Self::NoOperator => "sin_operador",
        }
    }
}

/// Un paro: `to_s` es `None` mientras sigue.
#[derive(Debug, Clone, PartialEq)]
pub struct Downtime {
    pub equipment_id: ElementId,
    pub cause: Cause,
    pub from_s: f64,
    pub to_s: Option<f64>,
}

impl Downtime {
    /// Horas dentro de [from, to].
    pub fn hours_in(&self, from_s: f64, to_s: f64) -> f64 {
        let a = self.from_s.max(from_s);
        let b = self.to_s.unwrap_or(to_s).min(to_s);
        (b - a).max(0.0) / 3600.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParetoRow {
    pub cause: Cause,
    pub hours: f64,
    pub count: u32,
    /// % acumulado, 0 a 100.
    pub cumulative_pct: f64,
}

/// Causas de mayor a menor tiempo, con el % acumulado. `only` filtra por equipo.
pub fn pareto(
    records: &[Downtime],
    from_s: f64,
    to_s: f64,
    only: Option<&ElementId>,
) -> Vec<ParetoRow> {
    let mut rows: Vec<ParetoRow> = Cause::ALL
        .into_iter()
        .map(|cause| {
            let mine = records
                .iter()
                .filter(|d| d.cause == cause && only.is_none_or(|id| &d.equipment_id == id))
                .filter(|d| d.hours_in(from_s, to_s) > 0.0);
            let (hours, count) =
                mine.fold((0.0, 0), |(h, n), d| (h + d.hours_in(from_s, to_s), n + 1));
            ParetoRow {
                cause,
                hours,
                count,
                cumulative_pct: 0.0,
            }
        })
        .filter(|r| r.count > 0)
        .collect();
    rows.sort_by(|a, b| b.hours.total_cmp(&a.hours));
    let total: f64 = rows.iter().map(|r| r.hours).sum();
    let mut acc = 0.0;
    for r in &mut rows {
        acc += r.hours;
        r.cumulative_pct = if total > 0.0 {
            100.0 * acc / total
        } else {
            0.0
        };
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pareto_sorts_and_accumulates() {
        let d = |cause, from_s, to_s| Downtime {
            equipment_id: ElementId::new("m"),
            cause,
            from_s,
            to_s,
        };
        let records = vec![
            d(Cause::Setup, 0.0, Some(3600.0)),
            d(Cause::Failure, 0.0, Some(7200.0)),
            d(Cause::Failure, 10_000.0, None),
        ];
        let rows = pareto(&records, 0.0, 10_000.0 + 3600.0, None);
        assert_eq!(rows[0].cause, Cause::Failure);
        assert_eq!(rows[0].count, 2);
        assert!((rows[0].hours - 3.0).abs() < 1e-9);
        assert!((rows[0].cumulative_pct - 75.0).abs() < 1e-9);
        assert!((rows[1].cumulative_pct - 100.0).abs() < 1e-9);
    }
}
