//! Estadísticas estilo Arena (ADR 0008): acumuladores por observación y persistentes en el
//! tiempo, lo de las entidades por tipo, el estado de equipos y materiales, y el reporte por
//! categorías con claves que los experimentos usan como variables de respuesta.

mod accum;
mod entity;
mod oee_rows;
mod plant;
mod report;
mod supply_rows;
mod transport_rows;

pub use accum::{Tally, TimeStat};
pub use entity::EntityStats;
pub use plant::{EquipmentStats, MaterialStats, PlantStats};
pub use report::{Category, Report, Row, report};
pub use supply_rows::{holding_cost, unit_price};
