//! v17 → v18: experimentos y sus corridas (`Project::experiments`, ADR 0007). El bloque es
//! opcional y vacío por defecto, así que el documento no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
