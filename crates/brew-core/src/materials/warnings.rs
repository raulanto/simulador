//! Avisos del almacén: stock bajo el punto de reorden, caducidad próxima o vencida y material
//! en cuarentena. Se calculan al momento; no cambian el estado.

use jiff::civil::Date;

use super::{Inventory, LotStatus};
use crate::id::ElementId;

/// Días antes de caducar en que se avisa.
pub const EXPIRY_NOTICE_DAYS: i32 = 30;

#[derive(Debug, Clone, PartialEq)]
pub enum WarningKind {
    BelowReorder { available: f64, reorder: f64 },
    ExpiresSoon { days: i32 },
    Expired,
    InQuarantine,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StockWarning {
    /// Material o lote interno al que se refiere.
    pub source: ElementId,
    /// Nombre del material, o lote interno con su material.
    pub label: String,
    pub kind: WarningKind,
}

impl StockWarning {
    pub fn describe(&self) -> String {
        match &self.kind {
            WarningKind::BelowReorder { available, reorder } => {
                format!(
                    "{}: {available:.3} disponible, bajo el punto de reorden ({reorder:.3})",
                    self.label
                )
            }
            WarningKind::ExpiresSoon { days } => format!("{}: caduca en {days} días", self.label),
            WarningKind::Expired => format!("{}: caducado", self.label),
            WarningKind::InQuarantine => {
                format!("{}: en cuarentena, falta inspeccionarlo", self.label)
            }
        }
    }
}

impl Inventory {
    pub fn warnings(&self, today: Date) -> Vec<StockWarning> {
        let mut out = Vec::new();
        for m in &self.materials {
            let available = self.available_of(&m.id);
            if available < m.reorder_point {
                out.push(StockWarning {
                    source: m.id.clone(),
                    label: m.name.clone(),
                    kind: WarningKind::BelowReorder {
                        available,
                        reorder: m.reorder_point,
                    },
                });
            }
        }
        for l in self
            .lots
            .iter()
            .filter(|l| self.on_hand(&l.id) > super::stock::EPS)
        {
            let kind = match (l.status, l.expires) {
                (LotStatus::Rejected, _) => continue,
                (LotStatus::Quarantine, _) => Some(WarningKind::InQuarantine),
                (_, Some(d)) if d <= today => Some(WarningKind::Expired),
                (_, Some(d)) => {
                    let days = (d - today).get_days();
                    (days <= EXPIRY_NOTICE_DAYS).then_some(WarningKind::ExpiresSoon { days })
                }
                _ => None,
            };
            let name = self
                .material(&l.material_id)
                .map_or("?", |m| m.name.as_str());
            out.extend(kind.map(|kind| StockWarning {
                source: l.id.clone(),
                label: format!("{} ({name})", l.id),
                kind,
            }));
        }
        out
    }
}
