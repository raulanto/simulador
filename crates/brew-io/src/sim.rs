use std::collections::HashMap;

use brew_core::{ElementId, EquipmentState};

use crate::error::IoError;
use crate::traits::{ActuatorSink, SignalSource};

/// Driver del modo Prueba. Esqueleto: guarda valores; el motor los alimentará en la fase 1c.
#[derive(Debug, Default)]
pub struct SimDriver {
    pub readings: HashMap<ElementId, f64>,
    pub outputs: HashMap<ElementId, EquipmentState>,
}

impl SignalSource for SimDriver {
    fn read(&mut self, sensor_id: &ElementId) -> Result<f64, IoError> {
        self.readings
            .get(sensor_id)
            .copied()
            .ok_or_else(|| IoError::NoReading(sensor_id.clone()))
    }
}

impl ActuatorSink for SimDriver {
    fn write(&mut self, equipment_id: &ElementId, state: EquipmentState) -> Result<(), IoError> {
        self.outputs.insert(equipment_id.clone(), state);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_driver_returns_stored_reading() {
        let id = ElementId::new("tt-101");
        let mut sim = SimDriver::default();
        assert_eq!(sim.read(&id), Err(IoError::NoReading(id.clone())));
        sim.readings.insert(id.clone(), 65.0);
        assert_eq!(sim.read(&id), Ok(65.0));
    }
}
