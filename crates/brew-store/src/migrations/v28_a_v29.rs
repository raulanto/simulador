//! v28 → v29: módulos activables (ADR 0016). Quien podía gestionar usuarios recibe
//! «Administrar módulos». Qué módulos usa el proyecto lo decide `file::from_str` con
//! `modules::detect` sobre el proyecto ya leído, no aquí sobre el JSON.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(roles) = doc.get_mut("roles").and_then(Value::as_array_mut) {
        for role in roles {
            let Some(perms) = role["permissions"].as_array_mut() else {
                continue;
            };
            if perms.iter().any(|p| p == "ManageUsers")
                && !perms.iter().any(|p| p == "ManageModules")
            {
                perms.push(Value::from("ManageModules"));
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    #[test]
    fn who_manages_users_manages_modules() {
        let doc = serde_json::json!({
            "roles": [
                { "permissions": ["OperateEquipment"] },
                { "permissions": ["ManageUsers"] }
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
            serde_json::json!(["ManageUsers", "ManageModules"])
        );
    }
}
