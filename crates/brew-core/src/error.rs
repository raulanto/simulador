//! Errores de coherencia del proyecto.

use thiserror::Error;

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum ProjectError {
    #[error("esquema {found} no soportado (se espera {expected})")]
    Schema { found: u32, expected: u32 },
    #[error("id duplicado: {0}")]
    DuplicateId(ElementId),
    #[error("etiqueta duplicada: {0}")]
    DuplicateTag(String),
    #[error("el sensor {sensor} apunta a un equipo inexistente: {equipment}")]
    UnknownEquipment {
        sensor: ElementId,
        equipment: ElementId,
    },
    #[error("el sensor {sensor} usa {found} pero su tipo mide en {expected}")]
    WrongUnit {
        sensor: ElementId,
        found: &'static str,
        expected: &'static str,
    },
    #[error("el sensor {0} tiene un rango, resolución, ganancia o periodo inválido")]
    InvalidSensor(ElementId),
    #[error("el equipo {0} tiene un tamaño inválido")]
    InvalidSize(ElementId),
    #[error("la conexión {connection} apunta a un puerto inexistente: {element}.{port}")]
    UnknownPort {
        connection: ElementId,
        element: ElementId,
        port: String,
    },
    #[error("la conexión {0} une puertos de tipo o sentido incompatible")]
    IncompatiblePorts(ElementId),
    #[error("{owner} se refiere a un elemento inexistente: {id}")]
    UnknownReference { owner: String, id: ElementId },
}
