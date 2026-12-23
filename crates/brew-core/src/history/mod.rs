//! Historial de corridas (ADR 0009): qué se guarda de una lectura (banda muerta e intervalo
//! máximo), agregados por minuto y por hora, y la diferencia entre dos escenarios con su
//! intervalo. La base (`brew-db`) solo guarda lo que esto decide; no hay SQL aquí.

mod aggregate;
mod diff;
mod reduce;
mod settings;

pub use aggregate::{Aggregator, Bucket, HOUR_S, MINUTE_S};
pub use diff::Difference;
pub use reduce::{Reducer, band_for};
pub use settings::{HistorySettings, MIN_LOG_WINDOW};
