//! Eventos de la línea de envasado (ADR 0013).

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PackagingEvent {
    /// Configuración de la línea guardada.
    Saved,
    Started {
        batch: String,
        bottles: u64,
    },
    /// Litros sacados del tanque de origen (el motor los descuenta).
    Drawn {
        liters: f64,
    },
    Finished {
        batch: String,
        bottles: u64,
        cases: u64,
        pallets: u64,
        rejected: u64,
        scrap_l: f64,
        lot: Option<ElementId>,
    },
}

impl PackagingEvent {
    pub fn describe(&self, source: &ElementId) -> String {
        match self {
            Self::Saved => "Línea de envasado guardada".into(),
            Self::Started { batch, bottles } => {
                format!("Empieza el envasado del lote {batch}: {bottles} botellas planeadas")
            }
            Self::Drawn { liters } => format!("{source}: salen {liters:.1} L a la llenadora"),
            Self::Finished {
                batch,
                bottles,
                cases,
                pallets,
                rejected,
                scrap_l,
                lot,
            } => {
                let lot = lot
                    .as_ref()
                    .map_or(String::new(), |l| format!(", lote de producto {l}"));
                format!(
                    "Termina el envasado del lote {batch}: {bottles} botellas buenas, {cases} \
                     cajas, {pallets} tarimas, {rejected} rechazadas y {scrap_l:.2} L de merma{lot}"
                )
            }
        }
    }
}
