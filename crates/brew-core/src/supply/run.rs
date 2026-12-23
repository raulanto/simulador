//! Lo que pasa en una corrida: órdenes de compra, pedidos de clientes y contadores por
//! material para el nivel de servicio. No se guarda en el proyecto.

use std::collections::BTreeMap;

use crate::id::ElementId;
use crate::sequence::Rng;

/// Una orden de compra simulada.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: String,
    pub material_id: ElementId,
    pub supplier_id: ElementId,
    pub quantity: f64,
    pub placed_s: f64,
    pub due_s: f64,
    /// El lote en que entró; `None` mientras va en camino.
    pub lot: Option<ElementId>,
    /// La recepción la rechazó (y por qué); ya no está en camino.
    pub refused: Option<String>,
    /// Ya llegó al muelle y va en un viaje al almacén (ADR 0015).
    pub moving: bool,
}

/// Contadores de un material.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MaterialRun {
    /// Pedido por clientes, servido al momento, perdido y pendiente.
    pub demanded: f64,
    pub filled: f64,
    pub lost: f64,
    pub backlog: f64,
    /// Veces que el disponible llegó a cero.
    pub stockouts: u32,
    /// Ciclos de reposición (órdenes recibidas) y los que no tuvieron quiebre.
    pub cycles: u32,
    pub cycles_ok: u32,
    pub orders: u32,
    /// Salidas por venta (para la rotación).
    pub sold: f64,
    pub(crate) out: bool,
    pub(crate) hit: bool,
    /// Nivel disponible en el tiempo (s, cantidad) para el diente de sierra.
    pub trace: Vec<(f64, f64)>,
}

impl MaterialRun {
    /// Fill rate: lo servido al momento entre lo pedido (1 sin pedidos).
    pub fn fill_rate(&self) -> f64 {
        if self.demanded > 0.0 {
            self.filled / self.demanded
        } else {
            1.0
        }
    }

    /// Nivel de servicio de ciclo: ciclos sin quiebre entre ciclos (1 sin ciclos).
    pub fn cycle_service(&self) -> f64 {
        if self.cycles > 0 {
            f64::from(self.cycles_ok) / f64::from(self.cycles)
        } else {
            1.0
        }
    }
}

/// Muestras del diente de sierra que se guardan, como mucho.
pub const TRACE_MAX: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SupplyRun {
    pub orders: Vec<Order>,
    pub materials: BTreeMap<ElementId, MaterialRun>,
    pub(crate) rng: Option<Rng>,
    /// Siguiente pedido de cliente de cada demanda (s), en el orden del proyecto.
    pub(crate) next_demand_s: Vec<f64>,
    /// Última revisión de cada material con revisión periódica (s).
    pub(crate) reviewed_s: BTreeMap<ElementId, f64>,
    pub(crate) checked_s: f64,
}

impl SupplyRun {
    pub fn open(&self) -> impl Iterator<Item = &Order> {
        self.orders
            .iter()
            .filter(|o| o.lot.is_none() && o.refused.is_none())
    }

    pub fn on_order(&self, material: &ElementId) -> f64 {
        self.open()
            .filter(|o| &o.material_id == material)
            .map(|o| o.quantity)
            .sum()
    }

    pub fn material(&self, id: &ElementId) -> Option<&MaterialRun> {
        self.materials.get(id)
    }

    /// Borra los contadores (fin del calentamiento); las órdenes en camino siguen.
    pub fn reset(&mut self) {
        for m in self.materials.values_mut() {
            *m = MaterialRun {
                backlog: m.backlog,
                out: m.out,
                ..MaterialRun::default()
            };
        }
    }

    pub(crate) fn sample(&mut self, material: &ElementId, t: f64, level: f64) {
        let tr = &mut self.materials.entry(material.clone()).or_default().trace;
        if tr.last().is_some_and(|(_, l)| (l - level).abs() < 1e-9) {
            return;
        }
        if tr.len() >= TRACE_MAX {
            // Se queda con una de cada dos para seguir cubriendo toda la corrida.
            let kept: Vec<_> = tr.iter().step_by(2).copied().collect();
            *tr = kept;
        }
        tr.push((t, level));
    }
}
