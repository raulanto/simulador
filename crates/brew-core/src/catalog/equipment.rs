//! Tipos de equipo del proyecto, definidos por datos: nombre, categoría, prefijo de etiqueta,
//! tamaño, potencia, puertos, datos de diseño y el modelo de simulación que usa el motor
//! (`EquipmentKind`). La clase (ISO 14224) sale del modelo. Un tipo nuevo para otra planta es un
//! dato que apunta a un modelo existente.

use serde::{Deserialize, Serialize};

use super::Design;
use crate::connection::{Port, PortDirection, PortKind};
use crate::equipment::{EquipmentClass, EquipmentKind};
use crate::id::ElementId;
use crate::layout::CATALOG;
use crate::units::SizeMm;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentType {
    pub id: ElementId,
    pub name: String,
    /// Agrupa en la paleta: «Recipientes», «Movimiento», «Calor»…
    #[serde(default)]
    pub category: String,
    /// Física que usa el motor para este tipo.
    pub model: EquipmentKind,
    /// Prefijo de la etiqueta, por ejemplo `TK`.
    pub prefix: String,
    pub size: SizeMm,
    #[serde(default)]
    pub power_w: Option<f64>,
    /// Puertos de fluido de entrada y de salida, por id (`in`, `glycol_in`…).
    #[serde(default)]
    pub inputs: Vec<String>,
    #[serde(default)]
    pub outputs: Vec<String>,
    /// Datos de diseño según su clase (esquema 9).
    #[serde(default)]
    pub design: Design,
}

impl ComponentType {
    /// Clase de equipo según ISO 14224.
    pub fn class(&self) -> EquipmentClass {
        self.model.class()
    }

    pub fn ports(&self) -> Vec<Port> {
        let port = |id: &String, direction| Port {
            id: id.clone(),
            kind: PortKind::Fluid,
            direction,
            dn: None,
        };
        let inputs = self.inputs.iter().map(|i| port(i, PortDirection::In));
        inputs
            .chain(self.outputs.iter().map(|o| port(o, PortDirection::Out)))
            .collect()
    }

    /// Lo que falla del tipo para guardarlo, si algo.
    pub fn problem(&self) -> Option<String> {
        self.problems().into_iter().next().map(|(_, p)| p)
    }

    /// Cada problema con su campo: `name`, `prefix`, `size`, `power_w` o uno de `Design`,
    /// para mostrarlo junto a él.
    pub fn problems(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        let prefix_ok = !self.prefix.is_empty()
            && self
                .prefix
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        if self.id.0.trim().is_empty() || self.name.trim().is_empty() {
            out.push(("name", "el tipo necesita id y nombre".into()));
        }
        if !prefix_ok {
            out.push((
                "prefix",
                format!(
                    "el prefijo «{}» debe ir en mayúsculas sin espacios",
                    self.prefix
                ),
            ));
        }
        if !(self.size.width > 0.0 && self.size.height > 0.0) {
            out.push(("size", "el tamaño debe ser mayor que 0 mm".into()));
        }
        if self.power_w.is_some_and(|w| !w.is_finite() || w < 0.0) {
            out.push(("power_w", "la potencia va de 0 W en adelante".into()));
        }
        out.extend(self.design.problems());
        out
    }
}

/// Id del tipo de catálogo de cada modelo en el catálogo base.
pub fn base_id(kind: EquipmentKind) -> ElementId {
    ElementId::new(format!("tipo-{}", format!("{kind:?}").to_lowercase()))
}

/// Los tipos de siempre (los de la cervecería y el elemento genérico del banco), como datos.
pub fn base_catalog() -> Vec<ComponentType> {
    CATALOG
        .iter()
        .map(|e| {
            let flow = |id: &str| e.has_flow.then(|| id.to_string());
            ComponentType {
                id: base_id(e.kind),
                name: e.kind.label().into(),
                category: e.kind.class().label().into(),
                model: e.kind,
                prefix: e.prefix.into(),
                size: e.size,
                power_w: e.power_w,
                inputs: flow("in")
                    .into_iter()
                    .chain(e.extra_inputs.iter().map(|s| s.to_string()))
                    .collect(),
                outputs: flow("out")
                    .into_iter()
                    .chain(e.extra_outputs.iter().map(|s| s.to_string()))
                    .collect(),
                design: Design::typical(e.kind),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_catalog_matches_the_fixed_one() {
        let base = base_catalog();
        assert_eq!(base.len(), CATALOG.len());
        for (t, e) in base.iter().zip(&CATALOG) {
            assert_eq!(t.prefix, e.prefix);
            assert_eq!(
                t.ports().len(),
                crate::layout::CatalogEntry::of(e.kind).ports().len()
            );
            assert!(t.problem().is_none(), "{t:?}");
        }
        let mut bad = base[0].clone();
        bad.prefix = "tk 1".into();
        assert!(bad.problem().is_some());
    }
}
