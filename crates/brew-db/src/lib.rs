//! Espacio de trabajo en SQLite (ADR 0001): proyectos, plantillas y bitácora de eventos, y
//! tablas propias de almacén, lotes y usuarios (ADR 0005).
//! El `.brew.json` sigue siendo el formato de importar y exportar.

mod error;
mod events;
mod projects;
mod schema;
mod summary;
mod tables;
mod templates;
mod workspace;

pub use error::DbError;
pub use projects::ProjectRow;
pub use summary::Summary;
pub use tables::LotRow;
pub use templates::{BUILTIN, TemplateRow};
pub use workspace::{Workspace, default_path};
