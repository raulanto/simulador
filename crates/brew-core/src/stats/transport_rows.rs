//! Filas de logística y transporte (ADR 0015): por vehículo y banda, y de la flota.

use super::report::{Category, Report};
use crate::plant::Plant;

pub(super) fn rows(r: &mut Report, plant: &Plant) {
    let t = &plant.project.transport;
    if t.vehicles.is_empty() && t.conveyors.is_empty() {
        return;
    }
    let run = plant.transport();
    let c = Category::Transport;
    let span = (plant.sim_time_s - run.since_s).max(0.0);
    let share = |x: f64| if span > 0.0 { x / span } else { 0.0 };
    let (mut busy, mut trips, mut km, mut congestion) = (0.0, 0.0, 0.0, 0.0);
    for (v, s) in t.vehicles.iter().zip(&run.vehicles) {
        let (id, name) = (v.id.0.as_str(), v.name.as_str());
        r.push(
            c,
            id,
            name,
            ("Utilización", "utilizacion", "%"),
            100.0 * share(s.busy_s),
        );
        r.push(c, id, name, ("Viajes", "viajes", ""), f64::from(s.trips));
        r.push(
            c,
            id,
            name,
            ("Viajes en vacío", "vacios", ""),
            f64::from(s.empty_trips),
        );
        r.push(
            c,
            id,
            name,
            ("Distancia", "distancia_km", "km"),
            s.distance_m / 1000.0,
        );
        r.push(c, id, name, ("Tiempo cargado", "cargado", "s"), s.loaded_s);
        r.push(c, id, name, ("Tiempo en vacío", "vacio", "s"), s.empty_s);
        r.push(
            c,
            id,
            name,
            ("Espera por carril", "congestion", "s"),
            s.congestion_s,
        );
        r.push(c, id, name, ("Cargando batería", "carga", "s"), s.charge_s);
        r.push(c, id, name, ("Fuera de servicio", "fuera", "s"), s.down_s);
        busy += s.busy_s;
        trips += f64::from(s.trips);
        km += s.distance_m / 1000.0;
        congestion += s.congestion_s;
    }
    for b in &t.conveyors {
        let s = run.conveyors.get(&b.id).cloned().unwrap_or_default();
        let (id, name) = (b.id.0.as_str(), b.name.as_str());
        r.push(
            c,
            id,
            name,
            ("Utilización", "utilizacion", "%"),
            100.0 * share(s.busy_s),
        );
        r.push(
            c,
            id,
            name,
            ("Cargas llevadas", "viajes", ""),
            f64::from(s.carried),
        );
        r.push(
            c,
            id,
            name,
            ("Cargas en la banda", "ocupacion", ""),
            share(s.load_s),
        );
    }
    let n = t.vehicles.len().max(1) as f64;
    let wait = if run.delivered > 0 {
        run.wait_sum_s / f64::from(run.delivered)
    } else {
        0.0
    };
    let fleet = "flota";
    let pending = run.waiting().count() as f64;
    r.push(
        c,
        fleet,
        "Flota",
        ("Utilización", "utilizacion", "%"),
        100.0 * share(busy / n),
    );
    r.push(c, fleet, "Flota", ("Viajes", "viajes", ""), trips);
    r.push(c, fleet, "Flota", ("Distancia", "distancia_km", "km"), km);
    r.push(
        c,
        fleet,
        "Flota",
        ("Espera por vehículo", "espera", "s"),
        wait,
    );
    r.push(
        c,
        fleet,
        "Flota",
        ("Espera por carril", "congestion", "s"),
        congestion,
    );
    r.push(
        c,
        fleet,
        "Flota",
        ("Entregados", "entregados", ""),
        f64::from(run.delivered),
    );
    r.push(
        c,
        fleet,
        "Flota",
        ("Viajes pendientes", "pendientes", ""),
        pending,
    );
    // Picking: varias cargas en un viaje ahorran los viajes que no se hicieron.
    let loaded: u32 = run.vehicles.iter().map(|v| v.trips).sum();
    let per_trip = if loaded > 0 {
        f64::from(run.loads) / f64::from(loaded)
    } else {
        0.0
    };
    r.push(
        c,
        fleet,
        "Flota",
        ("Cargas por viaje", "cargas_por_viaje", ""),
        per_trip,
    );
    r.push(
        c,
        fleet,
        "Flota",
        ("Viajes ahorrados", "viajes_ahorrados", ""),
        f64::from(run.loads.saturating_sub(loaded)),
    );
}
