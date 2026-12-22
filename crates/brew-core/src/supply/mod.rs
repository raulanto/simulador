//! Inventario y compras (ADR 0014, fase G): políticas de reposición por material, términos
//! de cada proveedor con tiempo de entrega sembrado, demanda de clientes y órdenes de compra
//! simuladas que entran como lotes por la recepción de siempre.

mod check;
mod run;

pub use check::problems;
pub use run::{MaterialRun, Order, SupplyRun};

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::sequence::Distribution;

/// Cuándo y cuánto pedir.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Rule {
    /// (s, Q): al cruzar el punto de reorden se piden `q`.
    FixedQty { q: f64 },
    /// (s, S): al cruzar el punto de reorden se pide lo que falta para `max` (mínimo y máximo).
    UpTo { max: f64 },
    /// (R, S): cada `every_days` se pide lo que falta para `max`, sin punto de reorden.
    Periodic { every_days: f64, max: f64 },
}

impl Rule {
    pub fn label(&self) -> String {
        match *self {
            Self::FixedQty { q } => format!("(s, Q) con Q = {q}"),
            Self::UpTo { max } => format!("(s, S) hasta {max}"),
            Self::Periodic { every_days, max } => format!("(R, S) cada {every_days} d hasta {max}"),
        }
    }
}

/// Stock de seguridad: fijo o por nivel de servicio de ciclo (0 a 1).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Safety {
    Fixed(f64),
    Service(f64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Policy {
    pub material_id: ElementId,
    pub supplier_id: ElementId,
    pub rule: Rule,
    /// Demanda que se espera por día (media y desviación), en la unidad del material.
    pub demand_per_day: f64,
    #[serde(default)]
    pub demand_sd_per_day: f64,
    pub safety: Safety,
    /// Vida de anaquel de lo que llega; sin ella el lote no caduca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shelf_days: Option<f64>,
}

/// Términos de compra con un proveedor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Terms {
    pub supplier_id: ElementId,
    /// Tiempo de entrega en días.
    pub lead_days: Distribution,
    #[serde(default)]
    pub min_order: f64,
    /// Se pide en múltiplos de esto (0 o 1: cualquier cantidad).
    #[serde(default)]
    pub multiple: f64,
    /// Costo fijo de cada pedido.
    #[serde(default)]
    pub order_cost: f64,
}

/// Pedidos de clientes que salen del almacén (de producto terminado, por lo común).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomerDemand {
    pub material_id: ElementId,
    /// Horas entre pedidos.
    pub every_h: Distribution,
    pub quantity: Distribution,
    /// Lo que falta queda pendiente (sí) o se pierde la venta (no).
    pub backorder: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Supply {
    /// Costo de mantener inventario: % anual sobre el valor.
    pub holding_pct_year: f64,
    pub policies: Vec<Policy>,
    pub terms: Vec<Terms>,
    pub demand: Vec<CustomerDemand>,
}

impl Default for Supply {
    fn default() -> Self {
        Self {
            holding_pct_year: 25.0,
            policies: Vec::new(),
            terms: Vec::new(),
            demand: Vec::new(),
        }
    }
}

/// Órdenes del operador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SupplyCommand {
    /// Pedido a mano de un material con política; sin cantidad, la de la política.
    Order {
        material_id: ElementId,
        quantity: Option<f64>,
    },
}

impl Supply {
    pub fn is_empty(&self) -> bool {
        self.policies.is_empty() && self.terms.is_empty() && self.demand.is_empty()
    }

    pub fn policy(&self, material: &ElementId) -> Option<&Policy> {
        self.policies.iter().find(|p| &p.material_id == material)
    }

    pub fn terms(&self, supplier: &ElementId) -> Option<&Terms> {
        self.terms.iter().find(|t| &t.supplier_id == supplier)
    }

    /// Tiempo de entrega de la política (media y desviación, días); 0 sin términos.
    pub fn lead_of(&self, p: &Policy) -> (f64, f64) {
        self.terms(&p.supplier_id)
            .map_or((0.0, 0.0), |t| (t.lead_days.mean(), sd(&t.lead_days)))
    }

    /// SS = z·√(L·σd² + d²·σL²); con L fijo queda z·σd·√L.
    pub fn safety_stock(&self, p: &Policy) -> f64 {
        match p.safety {
            Safety::Fixed(s) => s,
            Safety::Service(level) => {
                let (l, sl) = self.lead_of(p);
                let var = l * p.demand_sd_per_day.powi(2) + (p.demand_per_day * sl).powi(2);
                (z(level) * var.sqrt()).max(0.0)
            }
        }
    }

    /// s = d·L + SS.
    pub fn reorder_point(&self, p: &Policy) -> f64 {
        p.demand_per_day * self.lead_of(p).0 + self.safety_stock(p)
    }

    /// Lo que se pide con la posición `position`: según la regla, luego el mínimo y el múltiplo.
    pub fn order_size(&self, p: &Policy, position: f64) -> f64 {
        let raw = match p.rule {
            Rule::FixedQty { q } => q,
            Rule::UpTo { max } | Rule::Periodic { max, .. } => max - position,
        };
        if raw <= 0.0 {
            return 0.0;
        }
        let t = self.terms(&p.supplier_id);
        let q = raw.max(t.map_or(0.0, |t| t.min_order));
        match t.map_or(0.0, |t| t.multiple) {
            m if m > 1.0 => (q / m).ceil() * m,
            _ => q,
        }
    }
}

/// Desviación de una distribución (para el stock de seguridad).
pub fn sd(d: &Distribution) -> f64 {
    match *d {
        Distribution::Fixed(_) => 0.0,
        Distribution::Normal { sd, .. } | Distribution::Lognormal { sd, .. } => sd,
        Distribution::Triangular { min, mode, max } => {
            ((min * min + mode * mode + max * max - min * mode - min * max - mode * max) / 18.0)
                .max(0.0)
                .sqrt()
        }
        Distribution::Exponential { mean } => mean,
    }
}

/// z de la normal estándar para la probabilidad `p` (Acklam, error < 1,2e-9).
pub fn z(p: f64) -> f64 {
    let p = p.clamp(1e-9, 1.0 - 1e-9);
    const A: [f64; 6] = [
        -39.696_830_286_653_76,
        220.946_098_424_520_5,
        -275.928_510_446_968_7,
        138.357_751_867_269,
        -30.664_798_066_147_16,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -54.476_098_798_224_06,
        161.585_836_858_040_9,
        -155.698_979_859_886_6,
        66.801_311_887_719_72,
        -13.280_681_552_885_72,
    ];
    const C: [f64; 6] = [
        -0.007_784_894_002_430_293,
        -0.322_396_458_041_136_4,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        0.007_784_695_709_041_462,
        0.322_467_129_070_039_8,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    let tail = |q: f64| {
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    if p < 0.02425 {
        tail((-2.0 * p.ln()).sqrt())
    } else if p > 1.0 - 0.02425 {
        -tail((-2.0 * (1.0 - p).ln()).sqrt())
    } else {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(safety: Safety) -> (Supply, Policy) {
        let p = Policy {
            material_id: ElementId::new("m"),
            supplier_id: ElementId::new("s"),
            rule: Rule::FixedQty { q: 100.0 },
            demand_per_day: 10.0,
            demand_sd_per_day: 3.0,
            safety,
            shelf_days: None,
        };
        let s = Supply {
            terms: vec![Terms {
                supplier_id: ElementId::new("s"),
                lead_days: Distribution::Fixed(4.0),
                min_order: 0.0,
                multiple: 25.0,
                order_cost: 0.0,
            }],
            policies: vec![p.clone()],
            ..Supply::default()
        };
        (s, p)
    }

    #[test]
    fn z_matches_the_table() {
        assert!((z(0.95) - 1.644_854).abs() < 1e-5);
        assert!((z(0.5)).abs() < 1e-9);
        assert!((z(0.99) - 2.326_348).abs() < 1e-5);
        assert!((z(0.001) + 3.090_232).abs() < 1e-5);
    }

    #[test]
    fn safety_stock_and_reorder_point_with_known_numbers() {
        // SS = 1,645 × 3 × √4 = 9,869; s = 10 × 4 + SS.
        let (s, p) = policy(Safety::Service(0.95));
        assert!((s.safety_stock(&p) - 9.869_1).abs() < 1e-3);
        assert!((s.reorder_point(&p) - 49.869_1).abs() < 1e-3);
        let (s, p) = policy(Safety::Fixed(12.0));
        assert_eq!(s.reorder_point(&p), 52.0);
        // Q = 100 ya es múltiplo de 25; (s, S) hasta 130 con posición 42 → 88 → 100.
        assert_eq!(s.order_size(&p, 0.0), 100.0);
        let up = Policy {
            rule: Rule::UpTo { max: 130.0 },
            ..p
        };
        assert_eq!(s.order_size(&up, 42.0), 100.0);
        assert_eq!(s.order_size(&up, 140.0), 0.0);
    }
}
