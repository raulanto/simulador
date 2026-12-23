//! Nodo Transport (ADR 0015): la entidad pide sus viajes a la flota, espera vehículo (cuenta
//! como cola del nodo) y luego el viaje (tiempo en el paso), y sigue por «Sí» al llegar. Sin
//! vehículo o sin ruta sale por «No» con el motivo, o se va si el nodo no tiene «No».

use super::Plant;
use super::sequence_step::Entry;
use crate::event::Severity;
use crate::id::ElementId;
use crate::sequence::{Sequence, Step};
use crate::transport::{JobState, Payload, shortest};

impl Plant {
    pub(super) fn start_trip(&mut self, seq: &Sequence, i: usize, step: &Step) -> Entry {
        let p = &step.params;
        let t = &self.project.transport;
        let no = |why: String| Entry::Branch(seq.fail_index(i), why);
        let (Some(from), Some(to)) = (p.from_node.clone(), p.to_node.clone()) else {
            return no(format!("«{}» no tiene origen y destino", step.label));
        };
        if !t
            .vehicles
            .iter()
            .any(|v| p.vehicle_kind.is_none_or(|k| k == v.kind))
        {
            let what = p.vehicle_kind.map_or("vehículos", |k| k.label());
            return no(format!("no hay {what} en la flota"));
        }
        if shortest(t, &from, &to).is_none() {
            return no(format!("no hay ruta de «{from}» a «{to}»"));
        }
        let what = p
            .material_id
            .as_ref()
            .and_then(|m| self.project.inventory.material(m))
            .map_or(step.label.clone(), |m| m.name.clone());
        let mut trip = Vec::new();
        for _ in 0..p.count.max(1) {
            let (id, kind) = self.request(
                (from.clone(), to.clone()),
                what.clone(),
                (None, p.vehicle_kind),
                Payload::Nothing,
                p.quantity.max(0.0),
            );
            self.emit(ElementId::new("transporte"), Severity::Info, kind);
            trip.push(id);
        }
        if let Some(r) = &mut self.run {
            r.entity.trip = trip;
        }
        Entry::Stay
    }

    /// Ya la recogió un vehículo (todas sus cargas): deja de contar como espera.
    pub(super) fn trip_picked(&self) -> bool {
        self.trip_all(|j| j.picked_s.is_some())
    }

    pub(super) fn trip_arrived(&self) -> Result<(), String> {
        self.trip_all(|j| j.state == JobState::Delivered)
            .then_some(())
            .ok_or_else(|| "espera que llegue el viaje".into())
    }

    /// Un viaje que ya no está en la lista se entregó hace mucho (`TransportRun::prune`).
    fn trip_all(&self, f: impl Fn(&crate::transport::Job) -> bool) -> bool {
        let Some(r) = &self.run else { return true };
        r.entity
            .trip
            .iter()
            .all(|id| self.transport.job(*id).is_none_or(&f))
    }
}
