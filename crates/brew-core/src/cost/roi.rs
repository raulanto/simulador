//! Retorno de un cambio: escenario A (como está) contra B (con la inversión), por lote.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Roi {
    /// Lo que B ahorra contra A en cada lote (negativo si cuesta más).
    pub saving_per_batch: f64,
    pub saving_per_month: f64,
    /// Meses para recuperar la inversión; `None` si no ahorra.
    pub payback_months: Option<f64>,
    /// Lotes para recuperarla.
    pub payback_batches: Option<f64>,
    /// (ahorro de un año − inversión) / inversión, en %; `None` sin inversión.
    pub roi_year_pct: Option<f64>,
}

impl Roi {
    pub fn new(investment: f64, cost_a: f64, cost_b: f64, batches_per_month: f64) -> Self {
        let saving_per_batch = cost_a - cost_b;
        let saving_per_month = saving_per_batch * batches_per_month;
        let pays = saving_per_batch > 0.0;
        Self {
            saving_per_batch,
            saving_per_month,
            payback_months: (pays && saving_per_month > 0.0)
                .then(|| investment.max(0.0) / saving_per_month),
            payback_batches: pays.then(|| investment.max(0.0) / saving_per_batch),
            roi_year_pct: (investment > 0.0)
                .then(|| (saving_per_month * 12.0 - investment) / investment * 100.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Roi;

    #[test]
    fn known_numbers() {
        // Inversión 12 000; A cuesta 1 000 y B 800 por lote; 10 lotes al mes.
        let r = Roi::new(12_000.0, 1_000.0, 800.0, 10.0);
        assert_eq!(r.saving_per_batch, 200.0);
        assert_eq!(r.saving_per_month, 2_000.0);
        assert_eq!(r.payback_months, Some(6.0));
        assert_eq!(r.payback_batches, Some(60.0));
        assert_eq!(r.roi_year_pct, Some(100.0));
        let worse = Roi::new(5_000.0, 800.0, 900.0, 10.0);
        assert_eq!(
            (worse.payback_months, worse.roi_year_pct),
            (None, Some(-340.0))
        );
    }
}
