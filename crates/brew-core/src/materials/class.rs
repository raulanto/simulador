//! Clases de material como datos (ADR 0005): cada proyecto define las suyas con unidad base,
//! si piden lote del proveedor y caducidad, su política de salida, si la inspección es
//! obligatoria, el almacén por defecto y las condiciones de almacenamiento. El `model`
//! (`MaterialKind`) es lo que entiende el motor (la malta que convierte el macerado) y los KPI.

use serde::{Deserialize, Serialize};

use super::{Inventory, MaterialKind, MaterialUnit};
use crate::id::ElementId;
use crate::settings::PickPolicy;

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialClass {
    pub id: ElementId,
    pub code: String,
    pub name: String,
    pub unit: MaterialUnit,
    pub model: MaterialKind,
    /// Sin lote del proveedor se recibe como «S/L».
    #[serde(default = "yes")]
    pub requires_lot: bool,
    #[serde(default)]
    pub requires_expiry: bool,
    /// `None`: la del proyecto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<PickPolicy>,
    /// Inspección obligatoria aunque el proyecto no la pida.
    #[serde(default)]
    pub inspection: bool,
    /// Almacén donde se recibe si no se dice la ubicación.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse: Option<ElementId>,
    /// Rango de temperatura de almacenamiento, °C: la ubicación debe caber dentro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_c: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_c: Option<f64>,
    /// Otras condiciones: «seco, lejos de la luz».
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub storage: String,
}

impl MaterialClass {
    /// Las clases de siempre, con su unidad habitual: lote del proveedor sí, caducidad no y
    /// lo demás del proyecto.
    pub fn base(model: MaterialKind, unit: MaterialUnit) -> Self {
        let code = model.label().to_uppercase().chars().take(3).collect();
        Self {
            id: ElementId::new(format!("mc-{model:?}").to_lowercase()),
            code,
            name: model.label().into(),
            unit,
            model,
            requires_lot: true,
            requires_expiry: false,
            policy: None,
            inspection: false,
            warehouse: None,
            min_c: None,
            max_c: None,
            storage: String::new(),
        }
    }

    pub fn default_unit(model: MaterialKind) -> MaterialUnit {
        match model {
            MaterialKind::Water | MaterialKind::Sanitizer => MaterialUnit::Liter,
            MaterialKind::Yeast
            | MaterialKind::Bottle
            | MaterialKind::Cap
            | MaterialKind::Label
            | MaterialKind::Case
            | MaterialKind::Packaged => MaterialUnit::Piece,
            _ => MaterialUnit::Kilogram,
        }
    }

    /// Si la ubicación con ese rango cumple las condiciones de la clase (solo se compara lo
    /// que las dos dicen).
    pub fn fits(&self, min_c: Option<f64>, max_c: Option<f64>) -> bool {
        let low = matches!((self.min_c, min_c), (Some(c), Some(l)) if l < c);
        let high = matches!((self.max_c, max_c), (Some(c), Some(l)) if l > c);
        !(low || high)
    }
}

impl Inventory {
    pub fn class(&self, id: &ElementId) -> Option<&MaterialClass> {
        self.classes.iter().find(|c| &c.id == id)
    }

    pub fn class_of(&self, material: &ElementId) -> Option<&MaterialClass> {
        self.material(material)
            .and_then(|m| m.class.as_ref())
            .and_then(|c| self.class(c))
    }

    /// Primer problema de las clases o de cómo las usan los materiales.
    pub fn class_problem(&self) -> Option<String> {
        let mut seen = std::collections::HashSet::new();
        for c in &self.classes {
            if c.code.trim().is_empty() || c.name.trim().is_empty() {
                return Some("cada clase de material necesita código y nombre".into());
            }
            if !seen.insert(c.id.clone()) || !seen.insert(ElementId::new(c.code.to_lowercase())) {
                return Some(format!("la clase {} está repetida", c.code));
            }
            if let (Some(a), Some(b)) = (c.min_c, c.max_c)
                && a > b
            {
                return Some(format!(
                    "{}: la temperatura mínima pasa a la máxima",
                    c.code
                ));
            }
            if let Some(w) = &c.warehouse
                && !self.warehouses.iter().any(|x| &x.id == w)
            {
                return Some(format!("{}: el almacén {w} no existe", c.code));
            }
        }
        for m in &self.materials {
            let Some(id) = &m.class else { continue };
            let Some(c) = self.class(id) else {
                return Some(format!("{}: la clase {id} no existe", m.code));
            };
            if c.unit != m.unit || c.model != m.kind {
                return Some(format!(
                    "{} va en {} como {}, y la clase {} pide {} como {}",
                    m.code,
                    m.unit.symbol(),
                    m.kind.label(),
                    c.code,
                    c.unit.symbol(),
                    c.model.label()
                ));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_range_must_fit_the_class() {
        let mut c = MaterialClass::base(MaterialKind::Yeast, MaterialUnit::Piece);
        assert_eq!(c.id.0, "mc-yeast");
        assert_eq!(c.code, "LEV");
        c.min_c = Some(2.0);
        c.max_c = Some(8.0);
        assert!(c.fits(Some(4.0), Some(6.0)));
        assert!(
            c.fits(None, None),
            "sin rango en la ubicación no se compara"
        );
        assert!(!c.fits(Some(15.0), Some(25.0)));
    }
}
