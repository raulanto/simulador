//! v11 → v12: tuberías normalizadas (ADR 0003). El proyecto recibe las clases de tubería base y
//! cada tubería de fluido su especificación: el servicio se deduce de los puertos y de los
//! equipos, con la clase base de ese servicio, DN 25 (DN 15 en gases), un número correlativo
//! por servicio y el recorrido en codo de siempre (sin quiebres). Las señales quedan igual.

use std::collections::BTreeMap;

use brew_core::piping::{PipeSpec, Service, base_pipe_classes};
use brew_core::{EquipmentKind, PortKind};
use serde_json::Value;

use crate::error::StoreError;

fn equipment<'a>(doc: &'a Value, id: &str) -> Option<&'a Value> {
    doc["equipment"]
        .as_array()?
        .iter()
        .find(|e| e["id"].as_str() == Some(id))
}

fn kind(doc: &Value, id: &str) -> Option<EquipmentKind> {
    serde_json::from_value(equipment(doc, id)?["kind"].clone()).ok()
}

fn port_kind(doc: &Value, id: &str, port: &str) -> Option<PortKind> {
    let ports = equipment(doc, id)?["ports"].as_array()?;
    let p = ports.iter().find(|p| p["id"].as_str() == Some(port))?;
    serde_json::from_value(p["kind"].clone()).ok()
}

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if doc["pipe_classes"].as_array().is_none_or(Vec::is_empty) {
        doc["pipe_classes"] = serde_json::to_value(base_pipe_classes())?;
    }
    let lines = doc["connections"].as_array().cloned().unwrap_or_default();
    let mut numbers: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut specs = Vec::new();
    for c in &lines {
        let s = |k: &str, f: &str| c[k][f].as_str().unwrap_or_default().to_string();
        let (from, from_port, to, to_port) = (
            s("from", "element_id"),
            s("from", "port_id"),
            s("to", "element_id"),
            s("to", "port_id"),
        );
        let fluid = port_kind(&doc, &from, &from_port).is_none_or(|k| k == PortKind::Fluid);
        if !fluid || c.get("spec").is_some_and(|v| !v.is_null()) {
            specs.push(None);
            continue;
        }
        let supply = kind(&doc, &from) == Some(EquipmentKind::Valve)
            && !lines
                .iter()
                .any(|o| o["to"]["element_id"].as_str() == Some(from.as_str()));
        let service = Service::guess(
            (&from_port, &to_port),
            (kind(&doc, &from), kind(&doc, &to)),
            supply,
        );
        let n = numbers.entry(service.code()).or_insert(0);
        *n += 1;
        let mut spec = PipeSpec::for_service(service);
        spec.number = *n;
        specs.push(Some(serde_json::to_value(spec)?));
    }
    if let Some(list) = doc["connections"].as_array_mut() {
        for (c, spec) in list.iter_mut().zip(specs) {
            if let Some(spec) = spec {
                c["spec"] = spec;
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fluid_lines_get_a_numbered_spec_and_signals_do_not() {
        let doc = serde_json::json!({
            "equipment": [
                { "id": "v", "kind": "Valve", "ports": [{ "id": "out", "kind": "Fluid", "direction": "Out" }] },
                { "id": "t", "kind": "Tank", "ports": [
                    { "id": "in", "kind": "Fluid", "direction": "In" },
                    { "id": "s", "kind": "Signal", "direction": "Out" }] },
                { "id": "k", "kind": "Heater", "ports": [{ "id": "s", "kind": "Signal", "direction": "In" }] },
            ],
            "connections": [
                { "id": "l-1", "from": { "element_id": "v", "port_id": "out" }, "to": { "element_id": "t", "port_id": "in" } },
                { "id": "l-2", "from": { "element_id": "t", "port_id": "s" }, "to": { "element_id": "k", "port_id": "s" } },
            ],
        });
        let out = migrate(doc).unwrap_or_default();
        assert_eq!(out["connections"][0]["spec"]["service"], "Water");
        assert_eq!(out["connections"][0]["spec"]["number"], 1);
        assert_eq!(out["connections"][0]["spec"]["class_id"], "pc-pvc-agua");
        assert!(out["connections"][1].get("spec").is_none());
        assert!(out["pipe_classes"].as_array().is_some_and(|c| c.len() == 5));
    }
}
