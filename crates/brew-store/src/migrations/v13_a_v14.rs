//! v13 → v14: plataforma, segunda ronda (ADR 0005).
//! - El proyecto recibe su lista de etapas: E0 a E9 de la cervecería, con sus mismos nombres y
//!   las condiciones que ya tenía (siguen en `stages`, por id). Las etapas viejas guardadas por
//!   nombre (`"E2Mashing"`) se leen igual.
//! - El almacén único pasa a «Almacén principal» (o el nombre de la configuración), de materia
//!   prima, con una ubicación por cada texto que usaban los lotes y los pasos de recepción, más
//!   «Recepción», la de antes cuando no se decía. El id de cada ubicación es ese texto, así los
//!   lotes no cambian.
//! - Las nueve clases fijas (`MaterialKind`) pasan a datos con las mismas reglas de antes
//!   (lote del proveedor sí, caducidad no, política e inspección del proyecto) y la unidad de
//!   sus materiales; cada material queda en la de su tipo.

use brew_core::materials::{MaterialClass, MaterialKind, MaterialUnit};
use serde_json::{Value, json};

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if doc.get("stage_defs").is_none() {
        doc["stage_defs"] = serde_json::to_value(brew_core::brewing_stages())?;
    }
    let has_stores = doc
        .pointer("/inventory/warehouses")
        .is_some_and(|w| w.as_array().is_some_and(|a| !a.is_empty()));
    if !has_stores {
        let mut places = vec!["Recepción".to_string()];
        let mut add = |v: Option<&Value>| {
            if let Some(t) = v.and_then(Value::as_str).map(str::trim)
                && !t.is_empty()
                && !places.iter().any(|p| p == t)
            {
                places.push(t.into());
            }
        };
        for l in doc
            .pointer("/inventory/lots")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            add(l.get("location"));
        }
        for s in doc
            .get("sequences")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            for st in s
                .get("steps")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                add(st.pointer("/params/location"));
            }
        }
        let name = doc
            .pointer("/settings/store/warehouse")
            .and_then(Value::as_str)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or("Almacén principal")
            .to_string();
        let locations: Vec<Value> = places
            .iter()
            .map(|p| json!({ "id": p, "code": p, "name": p }))
            .collect();
        if !doc.get("inventory").is_some_and(Value::is_object) {
            doc["inventory"] = json!({});
        }
        doc["inventory"]["warehouses"] = json!([{
            "id": "alm-principal",
            "code": "AP",
            "name": name,
            "kind": "RawMaterial",
            "locations": locations,
        }]);
    }
    let has_classes = doc
        .pointer("/inventory/classes")
        .is_some_and(|c| c.as_array().is_some_and(|a| !a.is_empty()));
    if !has_classes {
        classes(&mut doc)?;
    }
    Ok(doc)
}

fn classes(doc: &mut Value) -> Result<(), StoreError> {
    let read = |m: &Value| -> Option<(MaterialKind, MaterialUnit)> {
        let kind = serde_json::from_value(m.get("kind")?.clone()).ok()?;
        let unit = serde_json::from_value(m.get("unit")?.clone()).ok()?;
        Some((kind, unit))
    };
    let materials = doc
        .pointer("/inventory/materials")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut list = Vec::new();
    for kind in MaterialKind::ALL {
        let unit = materials
            .iter()
            .filter_map(read)
            .find(|(k, _)| *k == kind)
            .map_or(MaterialClass::default_unit(kind), |(_, u)| u);
        list.push(MaterialClass::base(kind, unit));
    }
    if let Some(ms) = doc
        .pointer_mut("/inventory/materials")
        .and_then(Value::as_array_mut)
    {
        for m in ms {
            if let Some((kind, unit)) = read(m)
                && let Some(c) = list.iter().find(|c| c.model == kind && c.unit == unit)
            {
                m["class"] = json!(c.id);
            }
        }
    }
    if !doc.get("inventory").is_some_and(Value::is_object) {
        doc["inventory"] = json!({});
    }
    doc["inventory"]["classes"] = serde_json::to_value(list)?;
    Ok(())
}
