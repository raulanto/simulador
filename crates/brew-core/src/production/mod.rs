//! Lotes de producción y recetas: un lote reserva lo de su receta al crearse, consume en cada
//! etapa lo que le toca y se cierra en E9 con sus KPIs.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::event::UserId;
use crate::id::ElementId;
use crate::kpi::Kpis;
use crate::stage::Stage;

/// Cuánto de un material usa la receta, en qué etapa y en qué equipo se agrega.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeLine {
    pub material_id: ElementId,
    pub quantity: f64,
    pub stage: Stage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub into: Option<ElementId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: ElementId,
    pub name: String,
    /// Litros que se esperan al final.
    pub volume_l: f64,
    pub lines: Vec<RecipeLine>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatchStatus {
    Open,
    Closed,
    Cancelled,
}

impl BatchStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Abierto",
            Self::Closed => "Cerrado",
            Self::Cancelled => "Cancelado",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub id: ElementId,
    /// Código visible del lote de cerveza (B-0001…).
    pub code: String,
    pub recipe_id: ElementId,
    pub status: BatchStatus,
    pub created_by: UserId,
    pub created_at: Timestamp,
    /// Tiempo de simulación al crearlo y al cerrarlo, para los KPIs.
    pub started_s: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_s: Option<f64>,
    /// Número de orden del primer evento del lote en la bitácora de la sesión.
    #[serde(default)]
    pub first_event: u64,
    /// Densidad del mosto al entrar a fermentación, kg/m³ (para la eficiencia).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub og_density: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kpis: Option<Kpis>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BatchCommand {
    /// Crea el lote en la primera etapa y reserva toda la receta (FEFO o FIFO, según la
    /// política del material); si falta algo, no se crea.
    Create { recipe_id: ElementId },
    /// Libera lo reservado y no consumido.
    Cancel { batch_id: ElementId },
    /// En E9: calcula los KPIs, libera lo sobrante y archiva el lote.
    Close { batch_id: ElementId },
}

impl BatchCommand {
    pub fn subject(&self) -> Option<&ElementId> {
        match self {
            Self::Create { .. } => None,
            Self::Cancel { batch_id } | Self::Close { batch_id } => Some(batch_id),
        }
    }
}
