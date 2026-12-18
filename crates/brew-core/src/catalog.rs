//! Catálogo de componentes del proyecto, definido por datos: cada tipo tiene nombre, categoría,
//! prefijo de etiqueta, tamaño, potencia, puertos y el modelo de simulación que usa el motor
//! (`EquipmentKind`). Un tipo nuevo para otra planta es un dato que apunta a un modelo existente.

use serde::{Deserialize, Serialize};

use crate::connection::{Port, PortDirection, PortKind};
use crate::equipment::EquipmentKind;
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
}

impl ComponentType {
    pub fn ports(&self) -> Vec<Port> {
        let port = |id: &String, direction| Port {
            id: id.clone(),
            kind: PortKind::Fluid,
            direction,
        };
        let inputs = self.inputs.iter().map(|i| port(i, PortDirection::In));
        inputs
            .chain(self.outputs.iter().map(|o| port(o, PortDirection::Out)))
            .collect()
    }

    /// Lo que falla del tipo para guardarlo, si algo.
    pub fn problem(&self) -> Option<String> {
        let prefix_ok = !self.prefix.is_empty()
            && self
                .prefix
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        if self.id.0.trim().is_empty() || self.name.trim().is_empty() {
            Some("el tipo necesita id y nombre".into())
        } else if !prefix_ok {
            Some(format!(
                "el prefijo «{}» debe ir en mayúsculas sin espacios",
                self.prefix
            ))
        } else if !(self.size.width > 0.0 && self.size.height > 0.0) {
            Some("el tamaño debe ser mayor que 0 mm".into())
        } else if self.power_w.is_some_and(|w| !w.is_finite() || w < 0.0) {
            Some("la potencia va de 0 W en adelante".into())
        } else {
            None
        }
    }
}

fn category(kind: EquipmentKind) -> &'static str {
    use EquipmentKind::*;
    match kind {
        Tank | Fermenter | BrightTank => "Recipientes",
        Pump | Valve => "Movimiento",
        Heater | HeatExchanger | Chiller => "Calor y frío",
        ExhaustFan | Sparger => "Accesorios",
    }
}

/// Id del tipo de catálogo de cada modelo en el catálogo base.
pub fn base_id(kind: EquipmentKind) -> ElementId {
    ElementId::new(format!("tipo-{}", format!("{kind:?}").to_lowercase()))
}

/// Los diez tipos de siempre (los de la cervecería), como datos.
pub fn base_catalog() -> Vec<ComponentType> {
    CATALOG
        .iter()
        .map(|e| {
            let flow = |id: &str| e.has_flow.then(|| id.to_string());
            ComponentType {
                id: base_id(e.kind),
                name: e.kind.label().into(),
                category: category(e.kind).into(),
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
