//! Costo del transporte de la corrida (ADR 0015): por hora en servicio y por km.

use super::Concept;
use super::compute::Ctx;
use crate::plant::Plant;

pub(super) fn transport(c: &mut Ctx, plant: &Plant) {
    let t = &plant.project.transport;
    for (v, s) in t.vehicles.iter().zip(&plant.transport().vehicles) {
        let (h, km) = (s.busy_s / 3600.0, s.distance_m / 1000.0);
        if v.cost_per_h > 0.0 {
            let detail = format!("{h:.2} h × {}", c.money(v.cost_per_h));
            c.line(
                Concept::Transport,
                format!("{} en servicio", v.name),
                h * v.cost_per_h,
                detail,
            );
        }
        if v.cost_per_km > 0.0 {
            let detail = format!("{km:.2} km × {}", c.money(v.cost_per_km));
            c.line(
                Concept::Transport,
                format!("{} recorrido", v.name),
                km * v.cost_per_km,
                detail,
            );
        }
    }
}
