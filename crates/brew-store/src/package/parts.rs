//! Partir y unir el documento del proyecto (ADR 0017): cada campo de primer nivel pertenece a
//! una sola parte, que es un archivo del paquete y corresponde a un módulo del registro.

use std::collections::BTreeMap;

use brew_core::modules::ModuleId;
use serde_json::{Map, Value};

use crate::error::StoreError;

/// Una parte del paquete: archivo, módulo al que pertenece y campos del documento.
pub struct Part {
    pub file: &'static str,
    pub module: ModuleId,
    pub fields: &'static [&'static str],
}

/// Lo que va en `manifest.json` además de lo propio del paquete.
pub const MANIFEST_FIELDS: [&str; 4] = ["schema", "name", "mode", "modules"];

use ModuleId as M;

pub const PARTS: [Part; 15] = [
    Part {
        file: "plano.json",
        module: M::Drawing,
        fields: &["equipment", "connections", "drawing", "pipe_classes"],
    },
    Part {
        file: "catalogo.json",
        module: M::Equipment,
        fields: &["catalog", "instruments"],
    },
    Part {
        file: "instrumentacion.json",
        module: M::Sensors,
        fields: &["sensors", "interlocks"],
    },
    Part {
        file: "proceso.json",
        module: M::Process,
        fields: &["stages", "stage_defs", "sequences", "recipes", "batches"],
    },
    Part {
        file: "materiales.json",
        module: M::Materials,
        fields: &["inventory"],
    },
    Part {
        file: "usuarios.json",
        module: M::Users,
        fields: &["roles", "users"],
    },
    Part {
        file: "configuracion.json",
        module: M::Project,
        fields: &["settings"],
    },
    Part {
        file: "electrico.json",
        module: M::Electrical,
        fields: &["electrical"],
    },
    Part {
        file: "experimentos.json",
        module: M::Experiments,
        fields: &["experiments"],
    },
    Part {
        file: "formulas.json",
        module: M::Formulas,
        fields: &["formulas"],
    },
    Part {
        file: "costos.json",
        module: M::Costs,
        fields: &["costs"],
    },
    Part {
        file: "manufactura.json",
        module: M::Manufacturing,
        fields: &["manufacturing"],
    },
    Part {
        file: "envasado.json",
        module: M::Packaging,
        fields: &["packaging"],
    },
    Part {
        file: "inventario.json",
        module: M::Supply,
        fields: &["supply"],
    },
    Part {
        file: "logistica.json",
        module: M::Transport,
        fields: &["transport"],
    },
];

/// Manifiesto y archivo → contenido.
pub type Split = (Map<String, Value>, BTreeMap<&'static str, Value>);

/// La parte de un campo; `None` si es del manifiesto o si nadie lo declara.
pub fn part_of(field: &str) -> Option<&'static Part> {
    PARTS.iter().find(|p| p.fields.contains(&field))
}

/// El documento en (manifiesto, archivo → contenido). Un campo sin parte es un error: así un
/// campo nuevo del proyecto no se pierde en silencio al exportar.
pub fn split(doc: &Value) -> Result<Split, StoreError> {
    let Some(obj) = doc.as_object() else {
        return Err(StoreError::Package(
            "el documento no es un objeto JSON".into(),
        ));
    };
    let mut manifest = Map::new();
    let mut files: BTreeMap<&'static str, Map<String, Value>> =
        PARTS.iter().map(|p| (p.file, Map::new())).collect();
    for (k, v) in obj {
        if MANIFEST_FIELDS.contains(&k.as_str()) {
            manifest.insert(k.clone(), v.clone());
        } else if let Some(p) = part_of(k) {
            files
                .entry(p.file)
                .or_default()
                .insert(k.clone(), v.clone());
        } else {
            return Err(StoreError::Package(format!(
                "el campo «{k}» no tiene parte en el paquete (package/parts.rs)"
            )));
        }
    }
    Ok((
        manifest,
        files
            .into_iter()
            .map(|(f, m)| (f, Value::Object(m)))
            .collect(),
    ))
}

/// Une el manifiesto y las partes en el documento de siempre.
pub fn join(
    manifest: &Map<String, Value>,
    files: &BTreeMap<String, Value>,
) -> Result<Value, StoreError> {
    let mut doc = Map::new();
    for k in MANIFEST_FIELDS {
        if let Some(v) = manifest.get(k) {
            doc.insert(k.into(), v.clone());
        }
    }
    for p in &PARTS {
        let Some(part) = files.get(p.file) else {
            return Err(StoreError::Package(format!("falta {}", p.file)));
        };
        let Some(obj) = part.as_object() else {
            return Err(StoreError::Package(format!(
                "{} no es un objeto JSON",
                p.file
            )));
        };
        for (k, v) in obj {
            if !p.fields.contains(&k.as_str()) {
                return Err(StoreError::Package(format!(
                    "{} trae «{k}», que no es suyo",
                    p.file
                )));
            }
            doc.insert(k.clone(), v.clone());
        }
    }
    Ok(Value::Object(doc))
}
