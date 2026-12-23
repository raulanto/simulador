//! Costos de producción (fase E, ADR 0011): el modelo por proyecto (`CostSettings`), el
//! costeo de la corrida y de un lote (`run_cost`, `batch_cost`), el retorno de un cambio
//! (`Roi`) y los problemas de la configuración. Las tarifas pueden ser fórmulas (ADR 0010).

mod check;
mod compute;
mod inventory;
mod rate;
mod report;
mod roi;
mod settings;
#[cfg(test)]
mod tests;
mod transport;

pub use check::problems;
pub use compute::{batch_cost, current_batch, find_batch, run_cost};
pub use rate::Rate;
pub use report::{Concept, CostLine, CostReport};
pub use roi::Roi;
pub use settings::{
    CostSettings, Currency, Energy, Every, Labor, Overhead, Period, ResourceRate, Service,
    StandardCost,
};
