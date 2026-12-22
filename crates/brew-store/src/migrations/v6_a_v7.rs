//! v6 → v7: el proyecto trae su catálogo de componentes. Se llena con los tipos de base
//! (diez entonces; once desde el modelo genérico del esquema 17); los equipos no se tocan y se ligan a su tipo por el modelo de simulación.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if doc.get("catalog").is_none() {
        doc["catalog"] = serde_json::to_value(brew_core::catalog::base_catalog())?;
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_the_base_catalog_once() {
        let doc = migrate(serde_json::json!({ "schema": 6 })).unwrap_or_default();
        assert_eq!(
            doc["catalog"].as_array().map(Vec::len),
            Some(brew_core::catalog::base_catalog().len())
        );
        let own = serde_json::json!({ "schema": 6, "catalog": [] });
        assert_eq!(migrate(own.clone()).ok(), Some(own));
    }
}
