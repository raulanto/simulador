//! v3 → v4: roles y usuarios base, almacén, recetas y lotes de producción. Un archivo
//! anterior recibe los roles Operador, Supervisor y Administrador con un usuario cada uno, y
//! un almacén vacío.

use brew_core::auth::{default_roles, default_users};
use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(obj) = doc.as_object_mut() {
        if !obj.contains_key("roles") {
            obj.insert("roles".into(), serde_json::to_value(default_roles())?);
        }
        if !obj.contains_key("users") {
            obj.insert("users".into(), serde_json::to_value(default_users())?);
        }
    }
    Ok(doc)
}
