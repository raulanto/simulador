use brew_core::{ProjectError, SCHEMA_VERSION};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("no se pudo leer o escribir el archivo: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("falta el campo numérico \"schema\"")]
    MissingSchema,
    #[error("el archivo usa el esquema {0}, más nuevo que el soportado ({SCHEMA_VERSION})")]
    FutureSchema(u64),
    #[error("paquete .brewproj: {0}")]
    Package(String),
    #[error("proyecto inválido: {0}")]
    Invalid(#[from] ProjectError),
}
