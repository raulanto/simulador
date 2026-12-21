//! v8 → v9: catálogo de instrumentos aparte del de equipos (ADR 0002). El proyecto recibe los
//! instrumentos base; cada sensor apunta al instrumento por defecto de su variable; los tipos de
//! equipo base reciben sus datos de diseño típicos. Nada más cambia.

use brew_core::catalog::{Design, base_id, base_instruments, default_instrument};
use brew_core::{EquipmentKind, sensor::SensorKind};
use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if doc.get("instruments").is_none() {
        doc["instruments"] = serde_json::to_value(base_instruments())?;
    }
    if let Some(sensors) = doc.get_mut("sensors").and_then(Value::as_array_mut) {
        for s in sensors {
            if s.get("instrument").is_none()
                && let Some(kind) = s.get("kind").cloned()
            {
                let kind: SensorKind = serde_json::from_value(kind)?;
                s["instrument"] = serde_json::to_value(default_instrument(kind))?;
            }
        }
    }
    if let Some(types) = doc.get_mut("catalog").and_then(Value::as_array_mut) {
        for t in types {
            let Some(model) = t.get("model").cloned() else {
                continue;
            };
            let model: EquipmentKind = serde_json::from_value(model)?;
            let is_base = t.get("id") == Some(&serde_json::to_value(base_id(model))?);
            if t.get("design").is_none() && is_base {
                t["design"] = serde_json::to_value(Design::typical(model))?;
            }
        }
    }
    Ok(doc)
}
