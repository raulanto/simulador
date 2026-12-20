//! v9 → v10: los umbrales de cada sensor pasan a alarmas ISA-18.2 sin perder nada. Por sensor,
//! los umbrales «por encima» quedan como H y HH (el más bajo H si hay dos; uno solo, HH si era
//! crítico) y los «por debajo» como L y LL. La prioridad sale de la severidad (crítica → alta,
//! advertencia → media, informativa → baja), la banda muerta es la histéresis que ya se usaba
//! (1 % del rango, al menos la resolución) y el retardo de activación, los 3 s de antes.
//! La configuración recibe las unidades de visualización por omisión (las SI) y el catálogo, los
//! instrumentos base de análisis (pH, oxígeno disuelto, conductividad, CO₂, turbidez) que no tenga.

use brew_core::catalog::base_instruments;
use serde_json::{Value, json};

use crate::error::StoreError;

/// Retardo y histéresis del esquema 9 (`alert::book`).
const OLD_DELAY_S: f64 = 3.0;
const OLD_HYSTERESIS: f64 = 0.01;

fn priority(severity: &str) -> &'static str {
    match severity {
        "Critical" => "High",
        "Warning" => "Medium",
        _ => "Low",
    }
}

fn alarms(sensor: &Value) -> Vec<Value> {
    let range = |k| sensor["range"][k].as_f64().unwrap_or(0.0);
    let resolution = sensor["resolution"].as_f64().unwrap_or(0.0);
    let deadband = ((range("max") - range("min")) * OLD_HYSTERESIS).max(resolution);
    let thresholds = sensor["thresholds"].as_array().cloned().unwrap_or_default();
    let side = |comparison: &str| {
        let mut v: Vec<&Value> = thresholds
            .iter()
            .filter(|t| t["comparison"] == comparison)
            .collect();
        v.sort_by(|a, b| {
            let (a, b) = (a["value"].as_f64(), b["value"].as_f64());
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
        });
        v
    };
    let mut out = Vec::new();
    for (comparison, near, far) in [("Above", "High", "HighHigh"), ("Below", "Low", "LowLow")] {
        let mut list = side(comparison);
        if comparison == "Below" {
            list.reverse();
        }
        for (i, t) in list.iter().enumerate() {
            let severity = t["severity"].as_str().unwrap_or("Warning");
            let limit = match (list.len(), i) {
                (1, _) if severity == "Critical" => far,
                (1, _) => near,
                (_, 0) => near,
                _ => far,
            };
            out.push(json!({
                "limit": limit,
                "value": t["value"],
                "priority": priority(severity),
                "deadband": deadband,
                "on_delay_s": OLD_DELAY_S,
                "off_delay_s": 0.0,
                "mode": "InService",
            }));
        }
    }
    out
}

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(sensors) = doc.get_mut("sensors").and_then(Value::as_array_mut) {
        for s in sensors {
            if s.get("alarms").is_none() {
                s["alarms"] = Value::Array(alarms(s));
            }
            if let Some(o) = s.as_object_mut() {
                o.remove("thresholds");
            }
        }
    }
    if let Some(list) = doc.get_mut("instruments").and_then(Value::as_array_mut) {
        for i in base_instruments()
            .into_iter()
            .filter(|i| i.variable.is_analysis())
        {
            if !list.iter().any(|v| v["id"] == i.id.0.as_str()) {
                list.push(serde_json::to_value(i)?);
            }
        }
    }
    if let Some(settings) = doc.get_mut("settings").and_then(Value::as_object_mut) {
        settings
            .entry("units")
            .or_insert_with(|| json!({ "by_kind": {} }));
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_become_isa_alarms() {
        let doc = json!({ "sensors": [{
            "range": { "min": 0.0, "max": 120.0 },
            "resolution": 0.1,
            "thresholds": [
                { "severity": "Critical", "comparison": "Above", "value": 100.0 },
                { "severity": "Warning", "comparison": "Above", "value": 80.0 },
                { "severity": "Critical", "comparison": "Below", "value": 5.0 },
            ],
        }]});
        let out = migrate(doc).unwrap_or_default();
        let a = &out["sensors"][0]["alarms"];
        assert_eq!(a[0]["limit"], "High");
        assert_eq!(a[0]["value"], 80.0);
        assert_eq!(a[0]["priority"], "Medium");
        assert_eq!(a[1]["limit"], "HighHigh");
        assert_eq!(a[1]["priority"], "High");
        assert_eq!(a[2]["limit"], "LowLow");
        assert!((a[0]["deadband"].as_f64().unwrap_or(0.0) - 1.2).abs() < 1e-9);
        assert!(out["sensors"][0].get("thresholds").is_none());
    }
}
