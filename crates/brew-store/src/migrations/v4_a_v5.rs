//! v4 → v5: las secuencias pasan a ser un grafo de pasos. Cada lista se convierte en una
//! cadena explícita: cada paso recibe id (p1, p2…), enlace al siguiente (el último, al fin),
//! posición en el diagrama y la secuencia su paso inicial. El recorrido no cambia.

use brew_core::Sequence;
use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    if let Some(list) = doc.get_mut("sequences").and_then(Value::as_array_mut) {
        for s in list.iter_mut() {
            let seq: Sequence = serde_json::from_value(s.take())?;
            *s = serde_json::to_value(seq.into_graph())?;
        }
    }
    Ok(doc)
}
