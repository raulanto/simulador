//! v7 → v8: el proyecto trae su configuración (general, simulación, plano, almacén y alertas).
//! Los valores por defecto son los que el código usaba fijos: semilla 42, paso de 1 s,
//! cuadrícula de 50 mm con ajuste y FEFO.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if doc.get("settings").is_none() {
        doc["settings"] = serde_json::to_value(brew_core::Settings::default())?;
    }
    Ok(doc)
}
