//! v18 → v19: clase de tiempo por paso (`StepParams::value`) y llegadas sorteadas
//! (`StepParams::interarrival`), ADR 0008. Los dos son opcionales: sin ellos la clase sale del
//! tipo de nodo y las llegadas siguen el intervalo fijo, así que el documento no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
