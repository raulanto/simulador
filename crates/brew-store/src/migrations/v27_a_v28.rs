//! v27 → v28: nodo Transport en las secuencias y *picking* (ADR 0015). Lo nuevo es opcional
//! en el documento: un archivo viejo no tiene nodos Transport y abre igual.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
