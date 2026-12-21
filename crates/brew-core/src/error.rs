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
    #[error("{owner}: {value} está fuera del rango de {tag} ({min} a {max})")]
    OutOfRange {
        owner: String,
        tag: String,
        value: f64,
        min: f64,
        max: f64,
    },
    #[error("el paso «{0}» tiene un tiempo o un parámetro inválido")]
    InvalidStep(String),
    #[error("catálogo: {0}")]
    InvalidCatalog(String),
    #[error("configuración: {0}")]
    InvalidSettings(String),
    #[error("la secuencia «{0}» repite el id de paso {1}")]
    DuplicateStep(String, ElementId),
    #[error("{owner} se refiere a un elemento inexistente: {id}")]
    UnknownReference { owner: String, id: ElementId },
    #[error("interbloqueo {0}")]
    InvalidInterlock(String),
    #[error("tubería {0}")]
    InvalidPipe(String),
}
