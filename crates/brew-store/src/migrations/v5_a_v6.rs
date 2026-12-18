//! v5 → v6: los nodos toman las formas del diagrama de flujo (ISO 5807) y aparecen los módulos
//! estilo Arena. «Paso» pasa a Proceso; una «Espera» solo por tiempo, a Retardo; una que espera
//! una lectura, a Lectura de datos. Decisión y Autorización no cambian. El recorrido es el mismo.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    let steps = doc
        .get_mut("sequences")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|s| s.get_mut("steps").and_then(Value::as_array_mut))
        .flatten();
    for step in steps {
        let only_time = step
            .get("advance")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty() && a.iter().all(|c| c.get("ElapsedAtLeast").is_some()));
        let kind = match step.get("kind").and_then(Value::as_str) {
            Some("Action") => "Process",
            Some("Wait") if only_time => "Delay",
            Some("Wait") => "Data",
            _ => continue,
        };
        step["kind"] = Value::from(kind);
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn waits_become_delays_or_readings() {
        let doc = json!({"sequences": [{"steps": [
            {"kind": "Action"},
            {"kind": "Wait", "advance": [{"ElapsedAtLeast": {"seconds": 60.0}}]},
            {"kind": "Wait", "advance": [{"SensorAtLeast": {"sensor_id": "t", "value": 1.0}}]},
            {"kind": "Decision"},
        ]}]});
        let out = super::migrate(doc).unwrap_or_default();
        let kinds: Vec<_> = out["sequences"][0]["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| s["kind"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(kinds, ["Process", "Delay", "Data", "Decision"]);
    }
}
