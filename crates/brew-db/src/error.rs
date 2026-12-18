use brew_store::StoreError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("base de datos: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no hay proyecto «{0}» en la base")]
    UnknownProject(String),
    #[error("no hay plantilla «{0}» en la base")]
    UnknownTemplate(String),
    #[error("{0}")]
    Invalid(String),
    #[error("la base usa la versión {0}, más nueva que la soportada")]
    FutureSchema(i64),
}
