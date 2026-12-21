//! Una muestra de un sensor como la entrega un transmisor: tag, valor en la unidad del SI del
//! sensor con su código UCUM, estado NAMUR NE 107, marca de tiempo UTC y número de secuencia.

use brew_core::{ElementId, Ne107};
use jiff::Timestamp;

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub sensor_id: ElementId,
    pub tag: String,
    /// Correlativo por sensor, desde 1: un hueco es una muestra perdida.
    pub seq: u64,
    /// Cuándo se tomó (tiempo de simulación anclado a un inicio UTC).
    pub at: Timestamp,
    pub value: f64,
    pub ucum: &'static str,
    pub status: Ne107,
}

impl Sample {
    /// Calidad para el receptor: buena, dudosa o mala (NE 107: S y M dudosas, F y C malas).
    pub fn quality(&self) -> &'static str {
        match self.status {
            Ne107::Ok => "good",
            Ne107::OutOfSpecification | Ne107::MaintenanceRequired => "uncertain",
            Ne107::Failure | Ne107::FunctionCheck => "bad",
        }
    }
}
