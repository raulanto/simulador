//! v24 → v25: inventario y compras (ADR 0014). `Project::supply` es opcional y la
//! distribución lognormal es nueva: el documento no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
