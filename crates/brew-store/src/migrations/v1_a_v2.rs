//! v1 → v2: el proyecto guarda interbloqueos, reglas de etapa y secuencias (fase 1c).

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(obj) = doc.as_object_mut() {
        for key in ["interlocks", "stages", "sequences"] {
            obj.entry(key).or_insert_with(|| Value::Array(Vec::new()));
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_empty_lists_and_keeps_existing() {
        let doc = serde_json::json!({ "schema": 1, "sequences": [1] });
        let out = migrate(doc).ok();
        let out = out.as_ref();
        assert_eq!(
            out.and_then(|d| d["interlocks"].as_array()).map(Vec::len),
            Some(0)
        );
        assert_eq!(
            out.and_then(|d| d["sequences"].as_array()).map(Vec::len),
            Some(1)
        );
    }
}
