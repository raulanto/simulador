//! v26 → v27: logística y transporte (`Project::transport`, ADR 0015). Es opcional en el
//! documento: sin red todo sigue instantáneo, como antes.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
