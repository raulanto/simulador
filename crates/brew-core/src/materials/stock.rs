//! Existencias calculadas desde los movimientos y selección FEFO (primero lo que caduca antes).

use jiff::civil::Date;

use super::{Inventory, LotStatus, MaterialError, MovementKind};
use crate::id::ElementId;
use crate::settings::PickPolicy;

/// Cantidad por tomar de un lote.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub lot_id: ElementId,
    pub quantity: f64,
}

/// Margen para comparar cantidades con decimales.
pub(crate) const EPS: f64 = 1e-9;

impl Inventory {
    /// Lo que hay físicamente en el lote.
    pub fn on_hand(&self, lot: &ElementId) -> f64 {
        self.sum(lot, None, |k| match k {
            MovementKind::Receipt | MovementKind::Adjustment => 1.0,
            MovementKind::Consumption | MovementKind::Return => -1.0,
            MovementKind::Reservation | MovementKind::Release | MovementKind::Transfer => 0.0,
        })
    }

    /// Lo apartado del lote; con `batch`, solo lo de ese lote de producción.
    pub fn reserved(&self, lot: &ElementId, batch: Option<&ElementId>) -> f64 {
        self.sum(lot, batch, |k| match k {
            MovementKind::Reservation => 1.0,
            MovementKind::Release | MovementKind::Consumption => -1.0,
            _ => 0.0,
        })
    }

    /// Lo que se puede reservar: aprobado, fuera de un almacén de cuarentena, en existencia y
    /// sin apartar.
    pub fn available(&self, lot: &ElementId) -> f64 {
        match self.lot(lot) {
            Some(l) if l.status == LotStatus::Approved && !self.in_quarantine_store(lot) => {
                (self.on_hand(lot) - self.reserved(lot, None)).max(0.0)
            }
            _ => 0.0,
        }
    }

    /// Disponible de un material sumando sus lotes.
    pub fn available_of(&self, material: &ElementId) -> f64 {
        // `+ 0.0`: la suma vacía de f64 es -0.0 y se mostraría «-0.000».
        self.lots_of(material)
            .map(|l| self.available(&l.id))
            .sum::<f64>()
            + 0.0
    }

    pub fn on_hand_of(&self, material: &ElementId) -> f64 {
        self.lots_of(material)
            .map(|l| self.on_hand(&l.id))
            .sum::<f64>()
            + 0.0
    }

    pub fn lots_of<'a>(&'a self, material: &'a ElementId) -> impl Iterator<Item = &'a super::Lot> {
        self.lots.iter().filter(move |l| &l.material_id == material)
    }

    /// FEFO: primero lo que caduca antes (lo que no caduca, al final).
    pub fn fefo(
        &self,
        material: &ElementId,
        quantity: f64,
        today: Date,
    ) -> Result<Vec<Pick>, MaterialError> {
        self.pick(material, quantity, today, PickPolicy::Fefo)
    }

    /// Lotes de los que tomar `quantity` de un material según la política: FEFO (primero lo
    /// que caduca) o FIFO (primero lo que entró). Nunca lo caducado. Todo o nada.
    pub fn pick(
        &self,
        material: &ElementId,
        quantity: f64,
        today: Date,
        policy: PickPolicy,
    ) -> Result<Vec<Pick>, MaterialError> {
        // Lo caducado no se aparta.
        let mut lots: Vec<_> = self
            .lots_of(material)
            .filter(|l| self.available(&l.id) > EPS && l.expires.is_none_or(|d| d > today))
            .collect();
        // `lots` ya va en orden de entrada (así se agregan).
        if policy == PickPolicy::Fefo {
            lots.sort_by(|a, b| match (a.expires, b.expires) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            });
        }
        let mut left = quantity;
        let mut picks = Vec::new();
        for l in lots {
            if left <= EPS {
                break;
            }
            let take = self.available(&l.id).min(left);
            picks.push(Pick {
                lot_id: l.id.clone(),
                quantity: take,
            });
            left -= take;
        }
        if left > EPS {
            return Err(MaterialError::Shortage {
                material: material.clone(),
                needed: quantity,
                available: quantity - left,
            });
        }
        Ok(picks)
    }

    /// Lo reservado para un lote de producción de un material, en el orden en que se apartó.
    pub fn reserved_for(&self, batch: &ElementId, material: &ElementId) -> Vec<Pick> {
        let mut seen: Vec<ElementId> = Vec::new();
        for m in self.movements() {
            let ours = m.kind == MovementKind::Reservation && m.batch_id.as_ref() == Some(batch);
            let same = self
                .lot(&m.lot_id)
                .is_some_and(|l| &l.material_id == material);
            if ours && same && !seen.contains(&m.lot_id) {
                seen.push(m.lot_id.clone());
            }
        }
        seen.into_iter()
            .map(|lot_id| Pick {
                quantity: self.reserved(&lot_id, Some(batch)),
                lot_id,
            })
            .filter(|p| p.quantity > EPS)
            .collect()
    }

    fn sum(
        &self,
        lot: &ElementId,
        batch: Option<&ElementId>,
        sign: impl Fn(MovementKind) -> f64,
    ) -> f64 {
        self.movements()
            .iter()
            .filter(|m| &m.lot_id == lot && batch.is_none_or(|b| m.batch_id.as_ref() == Some(b)))
            .map(|m| sign(m.kind) * m.quantity)
            .sum::<f64>()
            + 0.0
    }
}
