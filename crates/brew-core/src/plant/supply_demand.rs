//! Pedidos de clientes (ADR 0014): lo pendiente sale primero; lo que falta queda pendiente o
//! se pierde. Cada venta es una reserva y un consumo sin lote de producción.

use super::Plant;
use super::inventory::Entry;
use super::supply::EPS;
use crate::event::{EventKind, Severity, SupplyEvent};
use crate::id::ElementId;
use crate::materials::MovementKind;

impl Plant {
    pub(super) fn serve_demand(&mut self, now: f64) {
        let demand = self.project.supply.demand.clone();
        if self.supply.next_demand_s.len() != demand.len() {
            let next = demand
                .iter()
                .map(|d| now + d.every_h.sample(self.supply_rng()) * 3600.0)
                .collect();
            self.supply.next_demand_s = next;
        }
        // Lo pendiente sale antes que lo nuevo.
        let backlogged: Vec<ElementId> = self
            .supply
            .materials
            .iter()
            .filter(|(_, m)| m.backlog > EPS)
            .map(|(id, _)| id.clone())
            .collect();
        for id in backlogged {
            let want = self.supply.materials[&id].backlog;
            let take = self.sell(&id, want);
            if let Some(m) = self.supply.materials.get_mut(&id) {
                m.backlog -= take;
            }
        }
        for (i, d) in demand.iter().enumerate() {
            while self.supply.next_demand_s[i] <= now {
                let q = d.quantity.sample(self.supply_rng());
                let gap = (d.every_h.sample(self.supply_rng()) * 3600.0).max(1.0);
                self.supply.next_demand_s[i] += gap;
                if q <= EPS {
                    continue;
                }
                let take = self.sell(&d.material_id, q);
                let short = q - take;
                let m = self
                    .supply
                    .materials
                    .entry(d.material_id.clone())
                    .or_default();
                m.demanded += q;
                m.filled += take;
                if short > EPS {
                    m.hit = true;
                    if d.backorder {
                        m.backlog += short;
                    } else {
                        m.lost += short;
                    }
                }
                let kind = SupplyEvent::Sold {
                    quantity: take,
                    short: if short > EPS { short } else { 0.0 },
                    backorder: d.backorder,
                };
                let sev = if short > EPS {
                    Severity::Warning
                } else {
                    Severity::Info
                };
                self.emit(d.material_id.clone(), sev, EventKind::Supply(kind));
            }
        }
    }

    /// Saca hasta `q` de lo disponible (FIFO o FEFO) y devuelve lo que salió.
    fn sell(&mut self, material: &ElementId, q: f64) -> f64 {
        let inv = &self.project.inventory;
        let take = q.min(inv.available_of(material));
        if take <= EPS {
            return 0.0;
        }
        let policy = self.project.pick_policy(material);
        let Ok(picks) = inv.pick(material, take, self.today(), policy) else {
            return 0.0;
        };
        for p in &picks {
            for kind in [MovementKind::Reservation, MovementKind::Consumption] {
                self.record(Entry {
                    kind,
                    lot: &p.lot_id,
                    quantity: p.quantity,
                    batch: None,
                    stage: None,
                    reason: "Venta a cliente",
                });
            }
        }
        let out: f64 = picks.iter().map(|p| p.quantity).sum();
        self.supply
            .materials
            .entry(material.clone())
            .or_default()
            .sold += out;
        out
    }
}
