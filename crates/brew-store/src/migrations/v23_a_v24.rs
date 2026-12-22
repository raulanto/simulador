//! v23 → v24: línea de envasado (ADR 0013). `Project::packaging`, `Lot::batch_id` y las clases
//! de material «Caja» y «Producto terminado» son opcionales o nuevas: el documento no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
