//! Configuración de la línea: máquinas, transportadores, formato e insumos.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Rinser,
    Filler,
    Capper,
    Labeler,
    Coder,
    Inspector,
    CasePacker,
    Palletizer,
}

impl Role {
    pub const ALL: [Role; 8] = [
        Self::Rinser,
        Self::Filler,
        Self::Capper,
        Self::Labeler,
        Self::Coder,
        Self::Inspector,
        Self::CasePacker,
        Self::Palletizer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rinser => "Enjuagadora",
            Self::Filler => "Llenadora",
            Self::Capper => "Tapadora",
            Self::Labeler => "Etiquetadora",
            Self::Coder => "Codificadora de lote y fecha",
            Self::Inspector => "Inspección",
            Self::CasePacker => "Encajonadora",
            Self::Palletizer => "Paletizadora",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Rinser => "enjuagadora",
            Self::Filler => "llenadora",
            Self::Capper => "tapadora",
            Self::Labeler => "etiquetadora",
            Self::Coder => "codificadora",
            Self::Inspector => "inspeccion",
            Self::CasePacker => "encajonadora",
            Self::Palletizer => "paletizadora",
        }
    }
}

/// Una máquina de la línea y el transportador que la sigue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Station {
    pub equipment_id: ElementId,
    pub role: Role,
    /// Unidades por minuto que sale de la máquina (botellas; cajas en la paletizadora).
    pub rate_per_min: f64,
    /// Cabezales (solo informativo en la llenadora).
    #[serde(default)]
    pub heads: u32,
    /// Rechazo al azar, en %.
    #[serde(default)]
    pub reject_pct: f64,
    /// Lo que acumula el transportador que sigue (unidades); la última no lo usa.
    pub buffer: u32,
    /// Cambio de formato al arrancar, en minutos.
    #[serde(default)]
    pub setup_min: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Packaging {
    /// Tanque del que se envasa (BT-301 en la cervecería).
    pub source_id: Option<ElementId>,
    pub bottle_ml: f64,
    /// Variación del llenado (desviación estándar) y llenado mínimo aceptado.
    pub fill_sd_ml: f64,
    pub min_fill_ml: f64,
    pub case_size: u32,
    pub cases_per_pallet: u32,
    /// Insumos: botella (enjuagadora o llenadora), tapa, etiqueta y caja, una por unidad.
    pub bottle_id: Option<ElementId>,
    pub cap_id: Option<ElementId>,
    pub label_id: Option<ElementId>,
    pub case_id: Option<ElementId>,
    /// CO₂ de purga y contrapresión por botella llenada, en kg.
    pub co2_id: Option<ElementId>,
    pub co2_kg_per_bottle: f64,
    /// Material del producto terminado (en piezas) y dónde se guarda.
    pub product_id: Option<ElementId>,
    pub location: String,
    pub stations: Vec<Station>,
}

impl Default for Packaging {
    fn default() -> Self {
        Self {
            source_id: None,
            bottle_ml: 355.0,
            fill_sd_ml: 2.0,
            min_fill_ml: 350.0,
            case_size: 24,
            cases_per_pallet: 60,
            bottle_id: None,
            cap_id: None,
            label_id: None,
            case_id: None,
            co2_id: None,
            co2_kg_per_bottle: 0.0,
            product_id: None,
            location: String::new(),
            stations: Vec::new(),
        }
    }
}

impl Packaging {
    pub fn is_empty(&self) -> bool {
        self.stations.is_empty()
    }

    pub fn station(&self, equipment: &ElementId) -> Option<&Station> {
        self.stations.iter().find(|s| &s.equipment_id == equipment)
    }

    /// Cuántas unidades de la estación anterior hacen una de esta.
    pub fn ratio(&self, role: Role) -> u32 {
        match role {
            Role::CasePacker => self.case_size.max(1),
            Role::Palletizer => self.cases_per_pallet.max(1),
            _ => 1,
        }
    }

    /// Botellas que caben en `liters`.
    pub fn bottles_for(&self, liters: f64) -> u64 {
        if self.bottle_ml > 0.0 && liters > 0.0 {
            (liters * 1000.0 / self.bottle_ml).floor() as u64
        } else {
            0
        }
    }

    /// Material que consume cada estación por unidad que entra, y cuánto.
    pub fn input_of(&self, i: usize) -> Option<(ElementId, f64)> {
        let s = self.stations.get(i)?;
        let first_bottle = self
            .stations
            .iter()
            .position(|s| matches!(s.role, Role::Rinser | Role::Filler));
        match s.role {
            _ if first_bottle == Some(i) && self.bottle_id.is_some() => {
                self.bottle_id.clone().map(|b| (b, 1.0))
            }
            Role::Capper => self.cap_id.clone().map(|m| (m, 1.0)),
            Role::Labeler => self.label_id.clone().map(|m| (m, 1.0)),
            Role::CasePacker => self.case_id.clone().map(|m| (m, 1.0)),
            _ => None,
        }
    }

    /// Unidades por segundo de la máquina más lenta en botellas (cuello de botella).
    pub fn bottleneck_per_s(&self) -> f64 {
        self.stations
            .iter()
            .map(|s| s.rate_per_min / 60.0 * self.ratio(s.role) as f64)
            .fold(f64::INFINITY, f64::min)
    }

    /// Insumos que pide la línea para `bottles` botellas: (material, cantidad).
    pub fn needs(&self, bottles: u64) -> Vec<(ElementId, f64)> {
        let mut out: Vec<(ElementId, f64)> = Vec::new();
        let mut add = |m: ElementId, q: f64| match out.iter_mut().find(|o| o.0 == m) {
            Some(o) => o.1 += q,
            None => out.push((m, q)),
        };
        for (i, s) in self.stations.iter().enumerate() {
            if let Some((m, per)) = self.input_of(i) {
                let units = if s.role == Role::CasePacker {
                    bottles.div_ceil(self.case_size.max(1) as u64)
                } else {
                    bottles
                };
                add(m, units as f64 * per);
            }
        }
        if let (Some(co2), true) = (&self.co2_id, self.co2_kg_per_bottle > 0.0) {
            add(co2.clone(), bottles as f64 * self.co2_kg_per_bottle);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(id: &str, role: Role) -> Station {
        Station {
            equipment_id: ElementId::new(id),
            role,
            rate_per_min: 60.0,
            heads: 0,
            reject_pct: 0.0,
            buffer: 10,
            setup_min: 0.0,
        }
    }

    #[test]
    fn needs_one_of_each_per_bottle_and_cases_by_size() {
        let p = Packaging {
            bottle_id: Some(ElementId::new("bot")),
            cap_id: Some(ElementId::new("tap")),
            label_id: Some(ElementId::new("eti")),
            case_id: Some(ElementId::new("caj")),
            co2_id: Some(ElementId::new("co2")),
            co2_kg_per_bottle: 0.002,
            case_size: 24,
            stations: vec![
                st("rn", Role::Rinser),
                st("fl", Role::Filler),
                st("cp", Role::Capper),
                st("lb", Role::Labeler),
                st("ck", Role::CasePacker),
            ],
            ..Packaging::default()
        };
        let n = p.needs(50);
        let q = |m: &str| n.iter().find(|x| x.0.0 == m).map(|x| x.1);
        assert_eq!(q("bot"), Some(50.0));
        assert_eq!(q("tap"), Some(50.0));
        assert_eq!(q("eti"), Some(50.0));
        assert_eq!(q("caj"), Some(3.0));
        assert!((q("co2").unwrap_or(0.0) - 0.1).abs() < 1e-9);
        assert_eq!(p.bottles_for(20.0), 56);
        // La encajonadora a 60 cajas/min hace 1440 botellas/min: el cuello es de 1/s.
        assert!((p.bottleneck_per_s() - 1.0).abs() < 1e-9);
    }
}
