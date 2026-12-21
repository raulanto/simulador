//! v10 → v11: cada interbloqueo recibe un id (`il-001`, `il-002`…, en orden) para editarlo,
//! rearmarlo o puentearlo, y los roles que podían editar reglas reciben los dos permisos
//! nuevos: «Editar alarmas» y «Puentear interbloqueos». Lo demás del esquema 11 (sensores en
//! tuberías, calibración, Y/O, retardo, enclavamiento y bypass) es opcional y vale vacío.

use serde_json::Value;

use crate::error::StoreError;

const NEW: [&str; 2] = ["EditAlarms", "BypassInterlocks"];

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(list) = doc["interlocks"].as_array_mut() {
        for (n, il) in list.iter_mut().enumerate() {
            if il["id"].as_str().is_none_or(str::is_empty) {
                il["id"] = Value::from(format!("il-{:03}", n + 1));
            }
        }
    }
    if let Some(roles) = doc["roles"].as_array_mut() {
        for role in roles {
            let Some(perms) = role["permissions"].as_array_mut() else {
                continue;
            };
            if perms.iter().any(|p| p == "EditRules") {
                for p in NEW {
                    if !perms.iter().any(|x| x == p) {
                        perms.push(Value::from(p));
                    }
                }
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_interlocks_and_extends_rule_editors() {
        let doc = serde_json::json!({
            "interlocks": [{ "description": "a" }, { "id": "propio" }],
            "roles": [
                { "permissions": ["OperateEquipment"] },
                { "permissions": ["EditRules", "EditAlarms"] },
            ],
        });
        let out = migrate(doc).unwrap_or_default();
        assert_eq!(out["interlocks"][0]["id"], "il-001");
        assert_eq!(out["interlocks"][1]["id"], "propio");
        assert_eq!(
            out["roles"][0]["permissions"].as_array().map(Vec::len),
            Some(1)
        );
        assert_eq!(
            out["roles"][1]["permissions"],
            serde_json::json!(["EditRules", "EditAlarms", "BypassInterlocks"])
        );
    }
}
