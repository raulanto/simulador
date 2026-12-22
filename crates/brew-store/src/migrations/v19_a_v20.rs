//! v19 → v20: configuración del historial (`Settings::history`, ADR 0009). El bloque es
//! opcional y toma sus valores por defecto, así que el documento no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
