//! Lo que la pantalla de inicio muestra de un proyecto o plantilla sin abrirlo: se lee del
//! documento guardado, sin migrarlo ni validarlo.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Summary {
    pub description: String,
    pub equipment: usize,
    pub sensors: usize,
    pub materials: usize,
    pub sequences: usize,
    pub catalog: usize,
    /// `Test` o `Real`.
    pub mode: String,
}

pub(crate) fn summary(doc: &str) -> Summary {
    let v: Value = serde_json::from_str(doc).unwrap_or_default();
    let count = |v: &Value| v.as_array().map_or(0, Vec::len);
    Summary {
        description: v["settings"]["general"]["description"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        equipment: count(&v["equipment"]),
        sensors: count(&v["sensors"]),
        materials: count(&v["inventory"]["materials"]),
        sequences: count(&v["sequences"]),
        catalog: count(&v["catalog"]),
        mode: v["mode"].as_str().unwrap_or("Test").to_string(),
    }
}
