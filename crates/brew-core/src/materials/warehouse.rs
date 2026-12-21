//! Almacenes y ubicaciones (ADR 0005). Un almacén tiene tipo (materia prima, en proceso,
//! producto terminado o cuarentena) y ubicaciones en jerarquía (zona › estante › posición) con
//! capacidad y rango de temperatura opcionales. Un lote está entero en una ubicación: la de su
//! recepción o la del último traspaso; eso sale de los movimientos, no se guarda aparte.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{Inventory, MovementKind};
use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WarehouseKind {
    #[default]
    RawMaterial,
    InProcess,
    FinishedGoods,
    /// Lo que está aquí no se aparta ni se consume, aunque esté aprobado.
    Quarantine,
}

impl WarehouseKind {
    pub const ALL: [WarehouseKind; 4] = [
        Self::RawMaterial,
        Self::InProcess,
        Self::FinishedGoods,
        Self::Quarantine,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::RawMaterial => "Materia prima",
            Self::InProcess => "En proceso",
            Self::FinishedGoods => "Producto terminado",
            Self::Quarantine => "Cuarentena",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Location {
    pub id: ElementId,
    /// Código corto y único en el proyecto: «A-01-03».
    pub code: String,
    #[serde(default)]
    pub name: String,
    /// Ubicación que la contiene (zona de un estante, estante de una posición).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<ElementId>,
    /// Cantidad máxima, sumada en la unidad de cada material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_c: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_c: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Warehouse {
    pub id: ElementId,
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub kind: WarehouseKind,
    #[serde(default)]
    pub locations: Vec<Location>,
}

impl Warehouse {
    /// «A-01 › R1 › P3»: el camino desde la raíz.
    pub fn path(&self, id: &ElementId) -> String {
        let mut parts = Vec::new();
        let mut at = self.locations.iter().find(|l| &l.id == id);
        while let Some(l) = at {
            if parts.len() > self.locations.len() {
                break;
            }
            parts.push(l.code.as_str());
            at = l
                .parent
                .as_ref()
                .and_then(|p| self.locations.iter().find(|x| &x.id == p));
        }
        parts.reverse();
        parts.join(" › ")
    }
}

impl Inventory {
    pub fn locations(&self) -> impl Iterator<Item = (&Warehouse, &Location)> {
        self.warehouses
            .iter()
            .flat_map(|w| w.locations.iter().map(move |l| (w, l)))
    }

    /// Por id, código o nombre (sin distinguir mayúsculas).
    pub fn find_location(&self, text: &str) -> Option<(&Warehouse, &Location)> {
        let t = text.trim().to_lowercase();
        self.locations().find(|(_, l)| {
            l.id.0.to_lowercase() == t || l.code.to_lowercase() == t || l.name.to_lowercase() == t
        })
    }

    /// Donde se recibe si no se dice: la primera ubicación del almacén `named` o del primero.
    pub fn default_location(&self, named: &str) -> Option<&Location> {
        self.warehouses
            .iter()
            .find(|w| w.name == named)
            .and_then(|w| w.locations.first())
            .or_else(|| self.locations().next().map(|(_, l)| l))
    }

    /// Ubicación actual del lote: la del último traspaso o la de la recepción.
    pub fn location_of(&self, lot: &ElementId) -> Option<ElementId> {
        self.movements()
            .iter()
            .rev()
            .find(|m| &m.lot_id == lot && m.kind == MovementKind::Transfer)
            .and_then(|m| m.to.clone())
            .or_else(|| self.lot(lot).map(|l| ElementId::new(l.location.clone())))
    }

    pub fn in_quarantine_store(&self, lot: &ElementId) -> bool {
        self.location_of(lot).is_some_and(|at| {
            self.locations()
                .any(|(w, l)| l.id == at && w.kind == WarehouseKind::Quarantine)
        })
    }

    /// Lotes que están en la ubicación y lo que hay de cada uno.
    pub fn stock_at(&self, location: &ElementId) -> Vec<(ElementId, f64)> {
        self.lots
            .iter()
            .filter(|l| self.location_of(&l.id).as_ref() == Some(location))
            .map(|l| (l.id.clone(), self.on_hand(&l.id)))
            .filter(|(_, q)| *q > super::stock::EPS)
            .collect()
    }

    /// Ubicaciones que algo usa: la recepción de un lote o un traspaso. No se pueden quitar.
    pub fn used_locations(&self) -> HashSet<ElementId> {
        self.lots
            .iter()
            .map(|l| ElementId::new(l.location.clone()))
            .chain(self.movements().iter().filter_map(|m| m.to.clone()))
            .collect()
    }

    /// Primer problema de los almacenes: ids o códigos repetidos, padres que no existen o en
    /// otro almacén, ciclos y rangos al revés.
    pub fn warehouse_problem(&self) -> Option<String> {
        let mut ids = HashSet::new();
        let mut codes = HashSet::new();
        for w in &self.warehouses {
            if w.code.trim().is_empty() || w.name.trim().is_empty() {
                return Some("cada almacén necesita código y nombre".into());
            }
            if !ids.insert(w.id.clone()) || !codes.insert(format!("alm:{}", w.code.to_lowercase()))
            {
                return Some(format!("el almacén {} está repetido", w.code));
            }
        }
        for (w, l) in self.locations() {
            if l.code.trim().is_empty() {
                return Some(format!("una ubicación de {} no tiene código", w.code));
            }
            if !ids.insert(l.id.clone()) || !codes.insert(l.code.to_lowercase()) {
                return Some(format!("la ubicación {} está repetida", l.code));
            }
            if let Some(p) = &l.parent
                && !w.locations.iter().any(|x| &x.id == p)
            {
                return Some(format!(
                    "{}: la ubicación que la contiene no está en {}",
                    l.code, w.code
                ));
            }
            if l.capacity.is_some_and(|c| !(c.is_finite() && c > 0.0)) {
                return Some(format!("{}: la capacidad debe ser mayor que 0", l.code));
            }
            if let (Some(a), Some(b)) = (l.min_c, l.max_c)
                && a > b
            {
                return Some(format!(
                    "{}: la temperatura mínima pasa a la máxima",
                    l.code
                ));
            }
            if w.path(&l.id).split(" › ").count() > w.locations.len() {
                return Some(format!("{}: la jerarquía hace un ciclo", l.code));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc(id: &str, parent: Option<&str>) -> Location {
        Location {
            id: ElementId::new(id),
            code: id.to_uppercase(),
            parent: parent.map(ElementId::new),
            ..Default::default()
        }
    }

    #[test]
    fn path_lookup_and_cycles() {
        let mut inv = Inventory::default();
        inv.warehouses.push(Warehouse {
            id: ElementId::new("w"),
            code: "AP".into(),
            name: "Principal".into(),
            kind: WarehouseKind::RawMaterial,
            locations: vec![
                loc("z1", None),
                loc("r1", Some("z1")),
                loc("p3", Some("r1")),
            ],
        });
        assert_eq!(inv.warehouse_problem(), None);
        assert_eq!(
            inv.warehouses[0].path(&ElementId::new("p3")),
            "Z1 › R1 › P3"
        );
        assert_eq!(
            inv.find_location("r1").map(|(_, l)| l.code.as_str()),
            Some("R1")
        );
        inv.warehouses[0].locations[0].parent = Some(ElementId::new("p3"));
        assert!(inv.warehouse_problem().is_some_and(|p| p.contains("ciclo")));
        inv.warehouses[0].locations[0].parent = Some(ElementId::new("nada"));
        assert!(inv.warehouse_problem().is_some());
    }
}
