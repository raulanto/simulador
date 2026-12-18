//! Plano en mm: cuadrícula, catálogo de equipos y medición. Sin píxeles: la interfaz convierte.

pub mod catalog;
pub mod grid;
pub mod measure;

pub use catalog::{CATALOG, CatalogEntry, new_equipment};
pub use grid::Grid;
pub use measure::{Measurement, distance, measure};
