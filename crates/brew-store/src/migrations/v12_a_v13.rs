//! v12 → v13: simulación del instrumento por sensor (`Sensor::sim`, ADR 0004) y fallas nuevas
//! (picos, pérdida de comunicación, batería baja). Los campos nuevos tienen valor por defecto
//! que deja al sensor leyendo la planta como antes, así que el documento no cambia: el
//! periodo de muestreo de cada sensor se respeta tal cual estaba.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
