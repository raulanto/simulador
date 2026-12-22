//! v21 → v22: costos de producción (ADR 0011). `Project::costs` y el precio del lote son
//! opcionales; los roles que podían editar reglas reciben «Ver y editar costos».

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(roles) = doc.get_mut("roles").and_then(Value::as_array_mut) {
        for role in roles {
            let Some(perms) = role["permissions"].as_array_mut() else {
                continue;
            };
            if perms.iter().any(|p| p == "EditRules") && !perms.iter().any(|p| p == "EditCosts") {
                perms.push(Value::from("EditCosts"));
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    #[test]
    fn rule_editors_get_the_cost_permission() {
        let doc = serde_json::json!({
            "roles": [
                { "permissions": ["OperateEquipment"] },
                { "permissions": ["EditRules"] },
                { "permissions": ["EditRules", "EditCosts"] }
            ]
        });
        let Ok(out) = super::migrate(doc) else {
            panic!("no migra")
        };
        assert_eq!(
            out["roles"][0]["permissions"],
            serde_json::json!(["OperateEquipment"])
        );
        assert_eq!(
            out["roles"][1]["permissions"],
            serde_json::json!(["EditRules", "EditCosts"])
        );
        assert_eq!(
            out["roles"][2]["permissions"],
            serde_json::json!(["EditRules", "EditCosts"])
        );
    }
}
