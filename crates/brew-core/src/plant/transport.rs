//! Viajes en la corrida (ADR 0015): se piden, se asignan al vehículo libre más cercano (o a su
//! banda) y al entregarse hacen lo que seguía (recibir la orden, pasar el lote de ubicación).
//! Sin red configurada no se pide nada y todo sigue instantáneo.

use super::Plant;
use crate::command::CommandError;
use crate::event::{EventKind, Severity, TransportEvent};
use crate::id::ElementId;
use crate::materials::InventoryCommand;
use crate::transport::{
    Job, JobState, MoveKind, Payload, TransportCommand, TransportRun, VehicleRun, VehicleState,
    shortest,
};

impl Plant {
    pub fn transport(&self) -> &TransportRun {
        &self.transport
    }

    /// Si hay regla para `kind`, pide el viaje y devuelve `true`; si no, quien llama lo hace
    /// al instante como antes.
    pub(crate) fn request_move(&mut self, kind: MoveKind, what: String, payload: Payload) -> bool {
        let Some(rule) = self.project.transport.rule(kind).cloned() else {
            return false;
        };
        if rule.conveyor.is_none() && self.project.transport.vehicles.is_empty() {
            return false;
        }
        let qty = match &payload {
            Payload::Receipt { order } => {
                self.supply.orders.get(*order).map_or(0.0, |o| o.quantity)
            }
            Payload::Transfer { lot_id, .. } => self.project.inventory.on_hand(lot_id),
            Payload::Nothing => 0.0,
        };
        let (_, kind) = self.request(
            (rule.from, rule.to),
            what,
            (rule.conveyor, rule.vehicle_kind),
            payload,
            qty,
        );
        self.emit(ElementId::new("transporte"), Severity::Info, kind);
        true
    }

    /// Pide un viaje y devuelve su número y el evento.
    pub(super) fn request(
        &mut self,
        (from, to): (ElementId, ElementId),
        what: String,
        (conveyor, vehicle_kind): (Option<ElementId>, Option<crate::transport::VehicleKind>),
        payload: Payload,
        qty: f64,
    ) -> (u64, EventKind) {
        let id = self.transport.next_job;
        self.transport.next_job += 1;
        let kind = TransportEvent::Requested {
            job: id,
            what: what.clone(),
            from: from.0.clone(),
            to: to.0.clone(),
        };
        self.transport.jobs.push(Job {
            id,
            from,
            to,
            what,
            conveyor,
            vehicle_kind,
            created_s: self.sim_time_s,
            picked_s: None,
            state: JobState::Waiting,
            payload,
            qty,
        });
        (id, EventKind::Transport(kind))
    }

    pub(super) fn transport_command(
        &mut self,
        c: &TransportCommand,
    ) -> Result<(ElementId, EventKind), CommandError> {
        let TransportCommand::Trip { from, to, what } = c;
        let t = &self.project.transport;
        if t.vehicles.is_empty() || shortest(t, from, to).is_none() {
            return Err(CommandError::InvalidParameter(format!(
                "no hay vehículos o no hay ruta de «{from}» a «{to}»"
            )));
        }
        let (_, kind) = self.request(
            (from.clone(), to.clone()),
            what.clone(),
            (None, None),
            Payload::Nothing,
            0.0,
        );
        Ok((ElementId::new("transporte"), kind))
    }

    /// Un paso del transporte, después de las compras.
    pub(super) fn advance_transport(&mut self, dt: f64) {
        let t = &self.project.transport;
        if t.vehicles.is_empty() && t.conveyors.is_empty() && self.transport.jobs.is_empty() {
            return;
        }
        if self.transport.vehicles.len() != t.vehicles.len() {
            self.transport.vehicles = t
                .vehicles
                .iter()
                .map(|v| VehicleRun {
                    at: v.home.clone(),
                    battery_pct: 100.0,
                    ..Default::default()
                })
                .collect();
        }
        self.mark_down();
        self.dispatch();
        let done = self.move_vehicles(dt);
        let mut done = done;
        done.extend(self.move_conveyors(dt));
        for (job, by) in done {
            self.deliver(job, by);
        }
        self.transport.prune();
    }

    fn mark_down(&mut self) {
        use crate::equipment::EquipmentState::{Fault, Maintenance, OffShift};
        for (i, v) in self.project.transport.vehicles.iter().enumerate() {
            let down = v.equipment_id.as_ref().is_some_and(|e| {
                self.project
                    .equipment(e)
                    .is_some_and(|e| matches!(e.state, Fault | Maintenance | OffShift))
            });
            if let Some(r) = self.transport.vehicles.get_mut(i) {
                r.down = down;
            }
        }
    }

    /// Cada viaje en espera, en orden de pedido, al vehículo libre más cercano que pueda.
    fn dispatch(&mut self) {
        let t = &self.project.transport;
        for j in 0..self.transport.jobs.len() {
            let job = self.transport.jobs[j].clone();
            if job.state != JobState::Waiting || job.conveyor.is_some() {
                continue;
            }
            if shortest(t, &job.from, &job.to).is_none() {
                continue;
            }
            let best = t
                .vehicles
                .iter()
                .zip(&self.transport.vehicles)
                .enumerate()
                .filter(|(_, (v, r))| {
                    r.state == VehicleState::Idle
                        && !r.down
                        && job.vehicle_kind.is_none_or(|k| k == v.kind)
                        && v.battery.as_ref().is_none_or(|b| r.battery_pct > b.low_pct)
                })
                .filter_map(|(i, (_, r))| Some((i, shortest(t, &r.at, &job.from)?)))
                .min_by(|a, b| a.1.length_m.total_cmp(&b.1.length_m));
            let Some((i, route)) = best else { continue };
            let extra = pick_along(t, &mut self.transport, j, i);
            let r = &mut self.transport.vehicles[i];
            if route.length_m > 0.0 {
                r.empty_trips += 1;
            }
            r.route = route;
            (r.leg, r.progress_m) = (0, 0.0);
            r.state = VehicleState::ToPickup;
            r.job = Some(job.id);
            r.extra = extra;
            self.transport.jobs[j].state = JobState::Assigned(i);
        }
    }

    fn deliver(&mut self, job: u64, by: String) {
        let now = self.sim_time_s;
        let Some(j) = self.transport.jobs.iter_mut().find(|j| j.id == job) else {
            return;
        };
        j.state = JobState::Delivered;
        let (payload, what, created) = (j.payload.clone(), j.what.clone(), j.created_s);
        self.transport.delivered += 1;
        let kind = TransportEvent::Delivered {
            job,
            what,
            by,
            seconds: now - created,
        };
        let source = ElementId::new("transporte");
        self.emit(source.clone(), Severity::Info, EventKind::Transport(kind));
        let failed = match payload {
            Payload::Nothing => None,
            Payload::Receipt { order } => {
                self.receive_order(order);
                None
            }
            Payload::Transfer { lot_id, location } => {
                let cmd = InventoryCommand::Transfer {
                    lot_id: lot_id.clone(),
                    to: location,
                    reason: format!("Viaje {job}"),
                };
                match self.inventory(&cmd) {
                    Ok((_, kind)) => {
                        self.emit(lot_id, Severity::Info, kind);
                        None
                    }
                    Err(e) => Some(e.to_string()),
                }
            }
        };
        if let Some(why) = failed {
            let kind = EventKind::Transport(TransportEvent::Failed { job, why });
            self.emit(source, Severity::Warning, kind);
        }
    }
}

/// *Picking*: las demás cargas en espera con el mismo origen y destino que caben en el
/// vehículo `v` junto con la del viaje `j` (en orden de pedido) van en el mismo viaje.
fn pick_along(
    t: &crate::transport::Transport,
    run: &mut TransportRun,
    j: usize,
    v: usize,
) -> Vec<u64> {
    let Some(vehicle) = t.vehicles.get(v) else {
        return Vec::new();
    };
    let (cap, kind) = (vehicle.capacity, vehicle.kind);
    let lead = run.jobs[j].clone();
    let mut load = lead.qty;
    let mut extra = Vec::new();
    for o in run.jobs.iter_mut().skip(j + 1) {
        let fits = cap <= 0.0 || load + o.qty <= cap + 1e-9;
        if o.state == JobState::Waiting
            && o.conveyor.is_none()
            && (o.from.clone(), o.to.clone()) == (lead.from.clone(), lead.to.clone())
            && o.vehicle_kind.is_none_or(|k| k == kind)
            && fits
        {
            load += o.qty;
            o.state = JobState::Assigned(v);
            extra.push(o.id);
        }
    }
    extra
}
