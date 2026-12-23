//! Espacio de trabajo en SQLite (ADR 0001): proyectos, plantillas y bitácora de eventos, y
//! tablas propias de almacén, lotes y usuarios (ADR 0005).
//! El `.brew.json` sigue siendo el formato de importar y exportar.

mod backup;
mod error;
mod events;
pub mod history;
mod parts;
mod projects;
mod schema;
mod summary;
mod tables;
mod templates;
mod ui_state;
mod workspace;

pub use backup::db_version;
pub use error::DbError;
pub use projects::ProjectRow;
pub use summary::Summary;
pub use tables::LotRow;
pub use templates::{BUILTIN, TemplateRow};
pub use ui_state::project_ui_key;
pub use workspace::{Workspace, default_path};
