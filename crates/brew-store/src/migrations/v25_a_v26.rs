//! v25 → v26: ventana de la bitácora en memoria (`HistorySettings::log_window`, 5 000 por
//! defecto). Es opcional en el documento: no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
