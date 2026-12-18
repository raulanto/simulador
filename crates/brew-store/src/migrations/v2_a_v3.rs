//! v2 → v3: estilo por equipo y por tubería, y restricciones de lo montado. Todo es opcional
//! y toma su valor por defecto al leer, así que solo cambia el número de versión.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
