//! v14 → v15: el dibujo del P&ID (`Project::drawing`, ADR 0006). Un proyecto con equipos recibe
//! un área «100 – General» que los encierra a todos con 500 mm de margen; no se renumera nada.
//! La hoja, las líneas de señal, las anotaciones y las guías empiezan vacías o por defecto.

use serde_json::{Value, json};

use crate::error::StoreError;

const MARGIN_MM: f64 = 500.0;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if doc.get("drawing").is_some() {
        return Ok(doc);
    }
    let boxes: Vec<(f64, f64, f64, f64)> = doc["equipment"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let n = |v: &Value| v.as_f64();
            Some((
                n(&e["position"]["x"])?,
                n(&e["position"]["y"])?,
                n(&e["size"]["width"])?,
                n(&e["size"]["height"])?,
            ))
        })
        .collect();
    if boxes.is_empty() {
        return Ok(doc);
    }
    let x0 = boxes.iter().map(|b| b.0).fold(f64::INFINITY, f64::min) - MARGIN_MM;
    let y0 = boxes.iter().map(|b| b.1).fold(f64::INFINITY, f64::min) - MARGIN_MM;
    let x1 = boxes
        .iter()
        .map(|b| b.0 + b.2)
        .fold(f64::NEG_INFINITY, f64::max)
        + MARGIN_MM;
    let y1 = boxes
        .iter()
        .map(|b| b.1 + b.3)
        .fold(f64::NEG_INFINITY, f64::max)
        + MARGIN_MM;
    doc["drawing"] = json!({
        "areas": [{
            "id": "area-001",
            "code": "100",
            "name": "General",
            "level": "Area",
            "points": [
                {"x": x0, "y": y0}, {"x": x1, "y": y0}, {"x": x1, "y": y1}, {"x": x0, "y": y1}
            ],
            "series": 100
        }]
    });
    Ok(doc)
}
