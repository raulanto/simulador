//! Eventos del almacén y de los lotes de producción. El origen es el lote interno o el lote
//! de cerveza, así cada uno tiene su bitácora.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::materials::LotStatus;
use crate::stage::Stage;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MaterialEvent {
    Received {
        material: String,
        quantity: f64,
        unit: String,
        supplier_lot: String,
        /// Entró aprobado: el proyecto o la clase no piden inspección.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        approved: bool,
    },
    Inspected {
        status: LotStatus,
        notes: String,
    },
    Reserved {
        batch: String,
        quantity: f64,
    },
    Released {
        batch: String,
        quantity: f64,
    },
    Consumed {
        batch: String,
        quantity: f64,
        stage: Stage,
        into: Option<ElementId>,
    },
    Adjusted {
        delta: f64,
        reason: String,
    },
    Returned {
        quantity: f64,
        reason: String,
    },
    /// El lote pasó de una ubicación a otra.
    Transferred {
        from: String,
        to: String,
    },
    /// El disponible quedó bajo el punto de reorden.
    BelowReorder {
        material: String,
        available: f64,
    },
}

impl MaterialEvent {
    pub fn describe(&self, lot: &ElementId) -> String {
        match self {
            Self::Received {
                material,
                quantity,
                unit,
                supplier_lot,
                approved,
            } => {
                let state = if *approved {
                    "aprobado sin inspección"
                } else {
                    "en cuarentena"
                };
                format!(
                    "{lot}: entraron {quantity:.3} {unit} de {material} (lote del proveedor {supplier_lot}), {state}"
                )
            }
            Self::Inspected { status, notes } if notes.is_empty() => {
                format!("{lot}: {}", status.label())
            }
            Self::Inspected { status, notes } => format!("{lot}: {} · {notes}", status.label()),
            Self::Reserved { batch, quantity } => {
                format!("{lot}: {quantity:.3} reservado para {batch}")
            }
            Self::Released { batch, quantity } => {
                format!("{lot}: {quantity:.3} liberado de {batch}")
            }
            Self::Consumed {
                batch,
                quantity,
                stage,
                into,
            } => {
                let at = into.as_ref().map_or(String::new(), |e| format!(" en {e}"));
                format!("{lot}: {quantity:.3} consumido por {batch} en {stage}{at}",)
            }
            Self::Adjusted { delta, reason } => format!("{lot}: ajuste de {delta:+.3} · {reason}"),
            Self::Returned { quantity, reason } => {
                format!("{lot}: {quantity:.3} devuelto al proveedor · {reason}")
            }
            Self::Transferred { from, to } => format!("{lot}: de {from} a {to}"),
            Self::BelowReorder {
                material,
                available,
            } => {
                format!("{material}: quedan {available:.3} disponibles, bajo el punto de reorden")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BatchEvent {
    Created {
        code: String,
        recipe: String,
    },
    Cancelled {
        code: String,
    },
    Closed {
        code: String,
    },
    /// Al entrar a una etapa no había lo reservado para consumir.
    Short {
        code: String,
        reason: String,
    },
}

impl BatchEvent {
    pub fn describe(&self, _: &ElementId) -> String {
        match self {
            Self::Created { code, recipe } => {
                format!("Lote {code} creado con la receta «{recipe}» y su material reservado")
            }
            Self::Cancelled { code } => format!("Lote {code} cancelado; se liberó lo reservado"),
            Self::Closed { code } => format!("Lote {code} cerrado con sus KPIs"),
            Self::Short { code, reason } => format!("Lote {code}: {reason}"),
        }
    }
}
