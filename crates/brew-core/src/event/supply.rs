//! Eventos del inventario y las compras (ADR 0014).

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SupplyEvent {
    /// Políticas, términos y demanda guardados.
    Saved,
    Ordered {
        order: String,
        material: String,
        quantity: f64,
        unit: String,
        due_days: f64,
    },
    /// La orden entró como el lote `lot`.
    Arrived {
        order: String,
        lot: ElementId,
    },
    /// La orden llegó pero la recepción la rechazó (por ejemplo, falta la caducidad).
    Refused {
        order: String,
        why: String,
    },
    /// Pedido de cliente: lo servido y lo que faltó (pendiente o perdido).
    Sold {
        quantity: f64,
        short: f64,
        backorder: bool,
    },
    StockOut {
        material: String,
    },
}

impl SupplyEvent {
    pub fn describe(&self, source: &ElementId) -> String {
        match self {
            Self::Saved => "Inventario y compras guardado".into(),
            Self::Ordered {
                order,
                material,
                quantity,
                unit,
                due_days,
            } => format!(
                "Orden de compra {order}: {quantity} {unit} de {material}, llega en {due_days:.1} d"
            ),
            Self::Arrived { order, lot } => format!("Llega la orden {order} como lote {lot}"),
            Self::Refused { order, why } => format!("La orden {order} no se pudo recibir: {why}"),
            Self::Sold {
                quantity,
                short,
                backorder,
            } => {
                let short = match (*short > 0.0, backorder) {
                    (false, _) => String::new(),
                    (true, true) => format!(", quedan {short} pendientes"),
                    (true, false) => format!(", se pierden {short}"),
                };
                format!("{source}: pedido de cliente, salen {quantity}{short}")
            }
            Self::StockOut { material } => format!("Quiebre de stock: se acabó {material}"),
        }
    }
}
