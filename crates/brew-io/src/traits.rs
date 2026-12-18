use brew_core::{ElementId, EquipmentState};

use crate::error::IoError;

/// Entrega lecturas de sensores, en la unidad del SI del sensor.
pub trait SignalSource {
    fn read(&mut self, sensor_id: &ElementId) -> Result<f64, IoError>;
}

/// Aplica el estado pedido a un equipo.
pub trait ActuatorSink {
    fn write(&mut self, equipment_id: &ElementId, state: EquipmentState) -> Result<(), IoError>;
}
