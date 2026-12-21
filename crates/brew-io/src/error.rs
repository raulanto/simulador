use brew_core::ElementId;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum IoError {
    #[error("sin hardware: el modo real no tiene driver en la fase 1")]
    NoHardware,
    #[error("sin lectura para el sensor {0}")]
    NoReading(ElementId),
    #[error("equipo inexistente: {0}")]
    UnknownEquipment(ElementId),
    #[error("no se pudo enviar: {0}")]
    Transport(String),
}
