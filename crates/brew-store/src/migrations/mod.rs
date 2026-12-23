//! Migraciones de esquema. Cada cambio agrega un archivo `vN_a_vN+1.rs`, su entrada en
//! `MIGRATIONS` y una prueba que carga un archivo de la versión anterior.

use brew_core::SCHEMA_VERSION;
use serde_json::Value;

use crate::error::StoreError;

mod v10_a_v11;
mod v11_a_v12;
mod v12_a_v13;
mod v13_a_v14;
mod v14_a_v15;
mod v15_a_v16;
mod v16_a_v17;
mod v17_a_v18;
mod v18_a_v19;
mod v19_a_v20;
mod v1_a_v2;
mod v20_a_v21;
mod v21_a_v22;
mod v22_a_v23;
mod v23_a_v24;
mod v24_a_v25;
mod v25_a_v26;
mod v26_a_v27;
mod v27_a_v28;
mod v28_a_v29;
mod v2_a_v3;
mod v3_a_v4;
mod v4_a_v5;
mod v5_a_v6;
mod v6_a_v7;
mod v7_a_v8;
mod v8_a_v9;
mod v9_a_v10;

/// Migración de la versión `n` a la `n + 1`. La posición en la lista es `n - 1`.
type Migration = fn(Value) -> Result<Value, StoreError>;

const MIGRATIONS: &[Migration] = &[
    v1_a_v2::migrate,
    v2_a_v3::migrate,
    v3_a_v4::migrate,
    v4_a_v5::migrate,
    v5_a_v6::migrate,
    v6_a_v7::migrate,
    v7_a_v8::migrate,
    v8_a_v9::migrate,
    v9_a_v10::migrate,
    v10_a_v11::migrate,
    v11_a_v12::migrate,
    v12_a_v13::migrate,
    v13_a_v14::migrate,
    v14_a_v15::migrate,
    v15_a_v16::migrate,
    v16_a_v17::migrate,
    v17_a_v18::migrate,
    v18_a_v19::migrate,
    v19_a_v20::migrate,
    v20_a_v21::migrate,
    v21_a_v22::migrate,
    v22_a_v23::migrate,
    v23_a_v24::migrate,
    v24_a_v25::migrate,
    v25_a_v26::migrate,
    v26_a_v27::migrate,
    v27_a_v28::migrate,
    v28_a_v29::migrate,
];

const _: () = assert!(MIGRATIONS.len() + 1 == SCHEMA_VERSION as usize);

/// Lleva un documento de cualquier versión anterior a la actual.
pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    let mut version = doc
        .get("schema")
        .and_then(Value::as_u64)
        .filter(|v| *v > 0)
        .ok_or(StoreError::MissingSchema)?;
    if version > u64::from(SCHEMA_VERSION) {
        return Err(StoreError::FutureSchema(version));
    }
    while version < u64::from(SCHEMA_VERSION) {
        doc = MIGRATIONS[(version - 1) as usize](doc)?;
        version += 1;
        doc["schema"] = Value::from(version);
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_zero_or_future_schema_is_rejected() {
        let check = |json: &str| migrate(serde_json::from_str(json).unwrap_or_default());
        assert!(matches!(
            check(r#"{"name":"x"}"#),
            Err(StoreError::MissingSchema)
        ));
        assert!(matches!(
            check(r#"{"schema":0}"#),
            Err(StoreError::MissingSchema)
        ));
        assert!(matches!(
            check(r#"{"schema":99}"#),
            Err(StoreError::FutureSchema(99))
        ));
    }

    #[test]
    fn current_schema_passes_unchanged() {
        let doc = serde_json::json!({ "schema": SCHEMA_VERSION, "name": "x" });
        assert_eq!(migrate(doc.clone()).ok(), Some(doc));
    }
}
