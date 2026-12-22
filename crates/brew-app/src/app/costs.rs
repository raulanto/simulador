//! Estado y acciones de la pestaña «Costos» (ADR 0011): qué se costea (la corrida o un lote),
//! el escenario A fijado para comparar, la inversión y los lotes por mes del ROI, y los cambios
//! a las tarifas, que van al dominio como `EditCommand::SetCosts` (con deshacer).

use brew_core::cost::{CostReport, CostSettings, Rate, batch_cost, current_batch, run_cost};
use brew_core::{Command, EditCommand, ElementId, Plant};

use super::PlantWindow;

/// Qué se costea.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Scope {
    #[default]
    Run,
    /// Un lote por id; `None` es el abierto o el último.
    Batch(Option<ElementId>),
}

#[derive(Debug, Clone)]
pub struct CostUi {
    pub scope: Scope,
    /// El escenario A para comparar con lo que se ve ahora (B).
    pub scenario_a: Option<CostReport>,
    pub investment: f64,
    pub batches_per_month: f64,
}

impl Default for CostUi {
    fn default() -> Self {
        Self {
            scope: Scope::Run,
            scenario_a: None,
            investment: 0.0,
            batches_per_month: 8.0,
        }
    }
}

/// El reporte de lo elegido, con la planta como está.
pub fn report_of(plant: &Plant, scope: &Scope) -> Option<CostReport> {
    match scope {
        Scope::Run => Some(run_cost(plant)),
        Scope::Batch(id) => {
            let id = id.clone().or_else(|| current_batch(plant))?;
            batch_cost(plant, &id)
        }
    }
}

/// Costo de un lote del reporte: el total si es un lote; en una corrida, el total entre los
/// lotes que empezaron (o el total si no hubo).
pub fn per_batch(r: &CostReport) -> f64 {
    if r.batches > 1 {
        r.total() / r.batches as f64
    } else {
        r.total()
    }
}

impl PlantWindow {
    /// Cambia la configuración de costos y la manda al dominio.
    pub fn cost_edit(&mut self, f: impl FnOnce(&mut CostSettings)) {
        let Ok(plant) = &self.plant else { return };
        let mut costs = plant.project.costs.clone();
        f(&mut costs);
        if costs == plant.project.costs {
            return;
        }
        self.run(Command::Edit(EditCommand::SetCosts {
            costs: Box::new(costs),
        }));
    }

    /// Lo escrito en un campo de tarifa: número o fórmula; si no se lee, el motivo en la barra.
    pub fn cost_rate(&mut self, text: &str, f: impl FnOnce(&mut CostSettings, Rate)) {
        match Rate::read(text) {
            Ok(r) => self.cost_edit(|c| f(c, r)),
            Err(e) => self.status = Some(format!("Tarifa no válida: {e}")),
        }
    }

    /// Fija lo que se ve ahora como escenario A.
    pub fn cost_pin(&mut self) {
        let Ok(plant) = &self.plant else { return };
        self.costs.scenario_a = report_of(plant, &self.costs.scope);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_run_is_split_by_its_batches() {
        use brew_core::cost::{Concept, CostLine, CostReport};
        let mut r = CostReport {
            batches: 4,
            ..CostReport::default()
        };
        r.lines.push(CostLine {
            concept: Concept::Energy,
            subject: "x".into(),
            amount: 100.0,
            detail: String::new(),
        });
        assert_eq!(super::per_batch(&r), 25.0);
        r.batches = 0;
        assert_eq!(super::per_batch(&r), 100.0);
    }
}
