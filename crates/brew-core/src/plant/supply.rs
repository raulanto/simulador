//! Inventario y compras en marcha (ADR 0014): revisa las políticas, coloca órdenes con tiempo
//! de entrega sembrado, las recibe como lotes por la recepción de siempre, atiende los pedidos
//! de clientes y cuenta los quiebres.

use super::{Change, Plant};
use crate::command::CommandError;
use crate::event::{EventKind, Severity, SupplyEvent};
use crate::id::ElementId;
use crate::materials::InventoryCommand;
use crate::sequence::Rng;
use crate::supply::{Order, Policy, Rule, SupplyCommand, SupplyRun};
use crate::transport::{MoveKind, Payload};

/// shortcut: las políticas y la demanda se revisan cada minuto simulado, no en cada paso (el
/// disponible se suma de los movimientos); bajar si hace falta precisión de segundos.
pub const REVIEW_S: f64 = 60.0;
const DAY_S: f64 = 86_400.0;
pub(super) const EPS: f64 = 1e-9;

impl Plant {
    pub fn supply(&self) -> &SupplyRun {
        &self.supply
    }

    /// Lo disponible más lo que viene en camino menos lo pendiente con clientes.
    pub fn inventory_position(&self, material: &ElementId) -> f64 {
        let backlog = self.supply.material(material).map_or(0.0, |m| m.backlog);
        self.project.inventory.available_of(material) + self.supply.on_order(material) - backlog
    }

    pub(super) fn supply_command(&mut self, c: &SupplyCommand) -> Result<Change, CommandError> {
        let SupplyCommand::Order {
            material_id,
            quantity,
        } = c;
        let p = self
            .project
            .supply
            .policy(material_id)
            .cloned()
            .ok_or_else(|| {
                CommandError::InvalidParameter(format!("{material_id} no tiene política de compra"))
            })?;
        let position = self.inventory_position(material_id);
        let q = quantity.unwrap_or_else(|| match p.rule {
            Rule::FixedQty { q } => q,
            _ => self.project.supply.order_size(&p, position),
        });
        if !(q.is_finite() && q > 0.0) {
            return Err(CommandError::InvalidParameter(
                "la cantidad del pedido debe ser mayor que 0".into(),
            ));
        }
        Ok(self.place_order(&p, q))
    }

    pub(super) fn supply_rng(&mut self) -> &mut Rng {
        let seed = self.project.settings.simulation.seed;
        self.supply
            .rng
            .get_or_insert_with(|| Rng::seeded(&format!("{seed}/compras")))
    }

    fn place_order(&mut self, p: &Policy, quantity: f64) -> Change {
        let lead = self
            .project
            .supply
            .terms(&p.supplier_id)
            .map(|t| t.lead_days);
        let days = lead.map_or(0.0, |d| d.sample(self.supply_rng()));
        let id = format!("OC-{:04}", self.supply.orders.len() + 1);
        let now = self.sim_time_s;
        self.supply.orders.push(Order {
            id: id.clone(),
            material_id: p.material_id.clone(),
            supplier_id: p.supplier_id.clone(),
            quantity,
            placed_s: now,
            due_s: now + days * DAY_S,
            lot: None,
            refused: None,
            moving: false,
        });
        self.supply
            .materials
            .entry(p.material_id.clone())
            .or_default()
            .orders += 1;
        let m = self.project.inventory.material(&p.material_id);
        let kind = SupplyEvent::Ordered {
            order: id,
            material: m.map_or(p.material_id.0.clone(), |m| m.name.clone()),
            quantity,
            unit: m.map_or(String::new(), |m| m.unit.symbol().into()),
            due_days: days,
        };
        (p.material_id.clone(), EventKind::Supply(kind))
    }

    pub(super) fn advance_supply(&mut self, _dt_s: f64) {
        let now = self.sim_time_s;
        if self.project.supply.is_empty()
            || (self.supply.rng.is_some() && now < self.supply.checked_s + REVIEW_S)
        {
            return;
        }
        self.supply_rng();
        self.supply.checked_s = now;
        self.receive_due(now);
        self.serve_demand(now);
        self.review(now);
        self.watch_stockouts(now);
    }

    fn receive_due(&mut self, now: f64) {
        let due: Vec<usize> = (0..self.supply.orders.len())
            .filter(|&i| {
                let o = &self.supply.orders[i];
                o.lot.is_none() && o.refused.is_none() && !o.moving && o.due_s <= now
            })
            .collect();
        for i in due {
            // Con red de transporte, del muelle al almacén toma su viaje (ADR 0015).
            let what = format!("orden {}", self.supply.orders[i].id);
            if self.request_move(MoveKind::Receipt, what, Payload::Receipt { order: i }) {
                self.supply.orders[i].moving = true;
                continue;
            }
            self.receive_order(i);
        }
    }

    /// Recibe la orden `i` como un lote nuevo (al llegar o al final de su viaje).
    pub(super) fn receive_order(&mut self, i: usize) {
        let Some(o) = self.supply.orders.get(i).cloned() else {
            return;
        };
        {
            let shelf = self
                .project
                .supply
                .policy(&o.material_id)
                .and_then(|p| p.shelf_days);
            let expires = shelf.and_then(|d| {
                self.today()
                    .checked_add(jiff::Span::new().days(d.ceil() as i64))
                    .ok()
            });
            let cmd = InventoryCommand::Receive {
                material_id: o.material_id.clone(),
                supplier_id: o.supplier_id.clone(),
                document: o.id.clone(),
                supplier_lot: o.id.clone(),
                quantity: o.quantity,
                expires,
                location: String::new(),
                order: Some(o.id.clone()),
                unit_cost: None,
            };
            match self.inventory(&cmd) {
                Ok((lot, kind)) => {
                    self.emit(lot.clone(), Severity::Info, kind);
                    self.supply.orders[i].lot = Some(lot.clone());
                    let m = self
                        .supply
                        .materials
                        .entry(o.material_id.clone())
                        .or_default();
                    m.cycles += 1;
                    if !m.hit {
                        m.cycles_ok += 1;
                    }
                    m.hit = false;
                    let kind = SupplyEvent::Arrived { order: o.id, lot };
                    self.emit(o.material_id, Severity::Info, EventKind::Supply(kind));
                }
                Err(e) => {
                    let why = e.to_string();
                    self.supply.orders[i].refused = Some(why.clone());
                    let kind = SupplyEvent::Refused { order: o.id, why };
                    self.emit(o.material_id, Severity::Warning, EventKind::Supply(kind));
                }
            }
        }
    }

    fn review(&mut self, now: f64) {
        for p in self.project.supply.policies.clone() {
            let position = self.inventory_position(&p.material_id);
            let order = match p.rule {
                Rule::Periodic { every_days, .. } => {
                    let last = self.supply.reviewed_s.get(&p.material_id).copied();
                    if last.is_some_and(|t| now < t + every_days * DAY_S) {
                        continue;
                    }
                    self.supply.reviewed_s.insert(p.material_id.clone(), now);
                    true
                }
                // Nunca dos órdenes a la vez del mismo material con revisión continua.
                _ => {
                    self.supply.on_order(&p.material_id) <= EPS
                        && position <= self.project.supply.reorder_point(&p) + EPS
                }
            };
            let q = self.project.supply.order_size(&p, position);
            if order && q > EPS {
                let (src, kind) = self.place_order(&p, q);
                self.emit(src, Severity::Info, kind);
            }
        }
    }

    fn watch_stockouts(&mut self, now: f64) {
        let s = &self.project.supply;
        let mut watched: Vec<ElementId> = Vec::new();
        for id in s
            .policies
            .iter()
            .map(|p| &p.material_id)
            .chain(s.demand.iter().map(|d| &d.material_id))
        {
            if !watched.contains(id) {
                watched.push(id.clone());
            }
        }
        for id in watched {
            let level = self.project.inventory.available_of(&id);
            self.supply.sample(&id, now, level);
            let m = self.supply.materials.entry(id.clone()).or_default();
            if level > EPS {
                m.out = false;
                continue;
            }
            if m.out {
                continue;
            }
            m.out = true;
            m.hit = true;
            m.stockouts += 1;
            let material = self
                .project
                .inventory
                .material(&id)
                .map_or(id.0.clone(), |x| x.name.clone());
            self.emit(
                id,
                Severity::Warning,
                EventKind::Supply(SupplyEvent::StockOut { material }),
            );
        }
    }
}
