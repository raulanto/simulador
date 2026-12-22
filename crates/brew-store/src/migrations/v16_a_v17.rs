//! v16 → v17: símbolo del banco por equipo y por anotación (\`Style::symbol\`,
//! \`Annotation::symbol\`), el modelo \`Generic\` y la capa eléctrica (\`Project::electrical\`),
//! todos opcionales. Lo único que cambia el documento: cada resistencia, extractor o difusor
//! suelto cuyo centro cae dentro de un recipiente queda anclado a él (con sus restricciones por
//! defecto), que es lo que el plano ya mostraba.

use brew_core::Project;
use brew_core::equipment::anchor::host_under;
use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(mut doc: Value) -> Result<Value, StoreError> {
    // El documento v16 ya se lee como proyecto: los campos nuevos tienen valor por defecto.
    let Ok(p) = serde_json::from_value::<Project>(doc.clone()) else {
        return Ok(doc);
    };
    let hosts: Vec<(usize, String)> = p
        .equipment
        .iter()
        .enumerate()
        .filter(|(_, e)| e.mounted_on.is_none())
        .filter_map(|(i, e)| host_under(&p, e).map(|h| (i, h.0)))
        .collect();
    let constraints =
        serde_json::to_value(brew_core::style::Constraints::default()).unwrap_or(Value::Null);
    if let Some(list) = doc.get_mut("equipment").and_then(Value::as_array_mut) {
        for (i, host) in hosts {
            let Some(e) = list.get_mut(i).and_then(Value::as_object_mut) else {
                continue;
            };
            e.insert("mounted_on".into(), Value::from(host));
            if e.get("constraints").is_none_or(Value::is_null) {
                e.insert("constraints".into(), constraints.clone());
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loose_heater_inside_a_tank_gets_anchored() {
        let tank = serde_json::json!({"id":"tk-1","tag":"TK-1","kind":"Tank","position":{"x":0.0,"y":0.0},"size":{"width":400.0,"height":500.0},"state":"Off","ports":[]});
        let heater = serde_json::json!({"id":"eh-1","tag":"EH-1","kind":"Heater","position":{"x":100.0,"y":200.0},"size":{"width":200.0,"height":100.0},"state":"Off","ports":[]});
        let far = serde_json::json!({"id":"eh-2","tag":"EH-2","kind":"Heater","position":{"x":5000.0,"y":0.0},"size":{"width":200.0,"height":100.0},"state":"Off","ports":[]});
        let mut doc = serde_json::to_value(Project::new("x")).unwrap_or_default();
        doc["schema"] = Value::from(16);
        doc["equipment"] = serde_json::json!([tank, heater, far]);
        if let Err(e) = serde_json::from_value::<Project>(doc.clone()) {
            panic!("{e}");
        }
        let out = migrate(doc).unwrap_or_default();
        assert_eq!(out["equipment"][1]["mounted_on"], "tk-1");
        assert!(out["equipment"][1]["constraints"].is_object());
        assert!(
            out["equipment"][2]
                .get("mounted_on")
                .is_none_or(Value::is_null)
        );
    }
}
