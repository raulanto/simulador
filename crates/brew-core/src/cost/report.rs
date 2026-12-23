//! El resultado: líneas por concepto y sujeto, con totales, costo por litro, ociosidad y la
//! parte del tiempo de las entidades que agrega valor (VA) y la que no (NVA).

use serde::{Deserialize, Serialize};

use super::Currency;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Concept {
    Materials,
    Scrap,
    Energy,
    Labor,
    ResourceBusy,
    ResourceIdle,
    ResourceUse,
    Services,
    Overhead,
    Waiting,
    EntityTime,
    /// Reparaciones y mantenimiento (ADR 0012).
    Maintenance,
    /// Costo de pedir y de mantener inventario (ADR 0014).
    Inventory,
    /// Vehículos por hora en servicio y por km (ADR 0015).
    Transport,
}

impl Concept {
    pub const ALL: [Self; 14] = [
        Self::Materials,
        Self::Scrap,
        Self::Energy,
        Self::Labor,
        Self::ResourceBusy,
        Self::ResourceIdle,
        Self::ResourceUse,
        Self::Services,
        Self::Overhead,
        Self::Waiting,
        Self::EntityTime,
        Self::Maintenance,
        Self::Inventory,
        Self::Transport,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Materials => "Materiales",
            Self::Scrap => "Merma",
            Self::Energy => "Energía",
            Self::Labor => "Mano de obra",
            Self::ResourceBusy => "Recursos ocupados",
            Self::ResourceIdle => "Recursos ociosos",
            Self::ResourceUse => "Recursos por uso",
            Self::Services => "Agua y servicios",
            Self::Overhead => "Indirectos",
            Self::Waiting => "Espera de entidades",
            Self::EntityTime => "Tiempo de entidades",
            Self::Maintenance => "Mantenimiento y reparaciones",
            Self::Inventory => "Compras e inventario",
            Self::Transport => "Transporte",
        }
    }

    /// Clave para fórmulas, consola e historial.
    pub fn key(self) -> &'static str {
        match self {
            Self::Materials => "materiales",
            Self::Scrap => "merma",
            Self::Energy => "energia",
            Self::Labor => "mano_obra",
            Self::ResourceBusy => "ocupado",
            Self::ResourceIdle => "ocioso",
            Self::ResourceUse => "uso",
            Self::Services => "servicios",
            Self::Overhead => "indirectos",
            Self::Waiting => "espera",
            Self::EntityTime => "entidades",
            Self::Maintenance => "mantenimiento",
            Self::Inventory => "inventario",
            Self::Transport => "transporte",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        let k = crate::formula::docs::fold(k).to_lowercase();
        Self::ALL.into_iter().find(|c| c.key() == k)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CostLine {
    pub concept: Concept,
    /// Material, recurso, rol, servicio…
    pub subject: String,
    pub amount: f64,
    /// Cómo salió: cantidad por precio.
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CostReport {
    pub currency: Currency,
    /// «Corrida» o el código del lote.
    pub scope: String,
    pub lines: Vec<CostLine>,
    pub hours: f64,
    /// Litros producidos (o esperados si aún no hay medida).
    pub liters: f64,
    pub batches: usize,
    /// Botellas buenas y cajas envasadas (ADR 0013).
    #[serde(default)]
    pub bottles: f64,
    #[serde(default)]
    pub cases: f64,
    /// Dinero del tiempo de entidades que agrega valor y del que no.
    pub value_added: f64,
    pub non_value_added: f64,
    /// Tarifas que no se pudieron calcular, materiales sin precio…
    pub problems: Vec<String>,
}

impl CostReport {
    pub fn total(&self) -> f64 {
        self.lines.iter().map(|l| l.amount).sum()
    }

    pub fn of(&self, c: Concept) -> f64 {
        self.lines
            .iter()
            .filter(|l| l.concept == c)
            .map(|l| l.amount)
            .sum()
    }

    pub fn per_liter(&self) -> Option<f64> {
        (self.liters > 0.0).then(|| self.total() / self.liters)
    }

    /// Todo el costo entre las botellas buenas (la cerveza ya va dentro).
    pub fn per_bottle(&self) -> Option<f64> {
        (self.bottles > 0.0).then(|| self.total() / self.bottles)
    }

    pub fn per_case(&self) -> Option<f64> {
        (self.cases > 0.0).then(|| self.total() / self.cases)
    }

    /// Parte del total que es recurso ocioso, en %.
    pub fn idle_pct(&self) -> f64 {
        let t = self.total();
        if t > 0.0 {
            100.0 * self.of(Concept::ResourceIdle) / t
        } else {
            0.0
        }
    }

    /// Totales por concepto, sin los que valen cero, en el orden de `Concept::ALL`.
    pub fn by_concept(&self) -> Vec<(Concept, f64)> {
        Concept::ALL
            .into_iter()
            .map(|c| (c, self.of(c)))
            .filter(|(_, v)| *v != 0.0)
            .collect()
    }

    /// Lo que se compara entre escenarios y se guarda en el historial: total, por litro, por
    /// concepto, ociosidad, VA y NVA.
    pub fn figures(&self) -> Vec<(String, String, f64)> {
        let mut out = vec![
            ("total".to_string(), "Costo total".to_string(), self.total()),
            (
                "por_litro".into(),
                "Costo por litro".into(),
                self.per_liter().unwrap_or(0.0),
            ),
            ("ocioso_pct".into(), "Ociosidad".into(), self.idle_pct()),
            ("va".into(), "Valor agregado".into(), self.value_added),
            (
                "nva".into(),
                "Sin valor agregado".into(),
                self.non_value_added,
            ),
        ];
        out.extend(
            Concept::ALL
                .into_iter()
                .map(|c| (c.key().to_string(), c.label().to_string(), self.of(c))),
        );
        out
    }
}
