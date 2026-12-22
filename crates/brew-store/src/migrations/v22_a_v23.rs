//! v22 → v23: manufactura (ADR 0012). `Project::manufacturing` es
//! opcional; los roles que podían editar reglas reciben «Mantenimiento y turnos».

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(roles) = doc.get_mut("roles").and_then(Value::as_array_mut) {
        for role in roles {
            let Some(perms) = role["permissions"].as_array_mut() else {
                continue;
            };
            if perms.iter().any(|p| p == "EditRules") && !perms.iter().any(|p| p == "Maintenance") {
                perms.push(Value::from("Maintenance"));
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    #[test]
    fn rule_editors_get_the_maintenance_permission() {
        let doc = serde_json::json!({
            "roles": [
                { "permissions": ["OperateEquipment"] },
                { "permissions": ["EditRules"] },
                { "permissions": ["EditRules", "Maintenance"] }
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
            serde_json::json!(["EditRules", "Maintenance"])
        );
        assert_eq!(
            out["roles"][2]["permissions"],
            serde_json::json!(["EditRules", "Maintenance"])
        );
    }
}
