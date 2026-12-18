use brew_core::{ElementId, EquipmentState};

use crate::error::IoError;
use crate::traits::{ActuatorSink, SignalSource};

/// Driver del modo Real. No hay hardware: todo devuelve `NoHardware`.
/// El software no sustituye el paro de emergencia físico ni las protecciones eléctricas.
#[derive(Debug, Default)]
pub struct RealDriver;

impl SignalSource for RealDriver {
    fn read(&mut self, _: &ElementId) -> Result<f64, IoError> {
        Err(IoError::NoHardware)
    }
}

impl ActuatorSink for RealDriver {
    fn write(&mut self, _: &ElementId, _: EquipmentState) -> Result<(), IoError> {
        Err(IoError::NoHardware)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_driver_reports_no_hardware() {
        let id = ElementId::new("tt-101");
        assert_eq!(RealDriver.read(&id), Err(IoError::NoHardware));
        assert_eq!(
            RealDriver.write(&id, EquipmentState::On),
            Err(IoError::NoHardware)
        );
    }
}
