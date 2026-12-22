//! v20 → v21: variables con nombre y hojas de cálculo (`Project::formulas`, ADR 0010). El
//! bloque es opcional y empieza vacío, así que el documento no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
