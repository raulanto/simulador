//! «flota» y «rutas [A B | viaje A B [QUÉ]]» (ADR 0015).

use super::{ConsoleError, Request};
use crate::command::Command;
use crate::id::ElementId;
use crate::plant::Plant;
use crate::transport::{TransportCommand, shortest};

pub(super) fn parse_routes(rest: &[&str]) -> Result<Request, ConsoleError> {
    match rest {
        [] => Ok(Request::Routes(None)),
        ["viaje", a, b, what @ ..] => {
            Ok(Request::Run(Command::Transport(TransportCommand::Trip {
                from: ElementId::new(*a),
                to: ElementId::new(*b),
                what: if what.is_empty() {
                    "carga".into()
                } else {
                    what.join(" ")
                },
            })))
        }
        [a, b] => Ok(Request::Routes(Some(((*a).into(), (*b).into())))),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

/// Cada vehículo y banda con su estado y contadores, y la flota.
pub fn fleet_answer(plant: &Plant) -> Vec<String> {
    let t = &plant.project.transport;
    if t.vehicles.is_empty() && t.conveyors.is_empty() {
        return vec!["No hay flota: configúrala en «Logística y transporte».".into()];
    }
    let run = plant.transport();
    let span = (plant.sim_time_s - run.since_s).max(1.0);
    let mut out: Vec<String> = t
        .vehicles
        .iter()
        .zip(&run.vehicles)
        .map(|(v, s)| {
            let battery = v.battery.as_ref().map_or(String::new(), |_| {
                format!(" · batería {:.0} %", s.battery_pct)
            });
            format!(
                "{} ({}): {} en {} · {} viajes ({} en vacío) · {:.2} km · utilización {:.1} % · \
                 espera por carril {:.0} s{battery}",
                v.name,
                v.kind.label(),
                s.label(),
                s.at,
                s.trips,
                s.empty_trips,
                s.distance_m / 1000.0,
                100.0 * s.busy_s / span,
                s.congestion_s
            )
        })
        .collect();
    for c in &t.conveyors {
        let s = run.conveyors.get(&c.id).cloned().unwrap_or_default();
        out.push(format!(
            "{} (banda): {} cargas encima · {} llevadas · utilización {:.1} %",
            c.name,
            s.items.len(),
            s.carried,
            100.0 * s.busy_s / span
        ));
    }
    let wait = if run.delivered > 0 {
        run.wait_sum_s / f64::from(run.delivered)
    } else {
        0.0
    };
    out.push(format!(
        "Flota: {} entregados · {} pendientes · espera media por vehículo {wait:.0} s",
        run.delivered,
        run.waiting().count()
    ));
    out
}

/// La red, o la ruta más corta entre dos nodos.
pub fn routes_answer(plant: &Plant, between: Option<(&str, &str)>) -> Vec<String> {
    let t = &plant.project.transport;
    if let Some((a, b)) = between {
        return match shortest(t, &ElementId::new(a), &ElementId::new(b)) {
            Some(r) => {
                let path: Vec<&str> = r.nodes.iter().map(|n| n.0.as_str()).collect();
                vec![format!("{} · {:.1} m", path.join(" → "), r.length_m)]
            }
            None => vec![format!("No hay ruta de «{a}» a «{b}».")],
        };
    }
    if t.nodes.is_empty() {
        return vec!["No hay red de rutas: dibújala con la capa «Rutas» del plano.".into()];
    }
    let mut out: Vec<String> = t
        .nodes
        .iter()
        .map(|n| {
            format!(
                "{} «{}» en ({:.1}; {:.1}) m",
                n.id,
                n.name,
                n.x_mm / 1000.0,
                n.y_mm / 1000.0
            )
        })
        .collect();
    out.extend(t.segments.iter().map(|s| {
        let mut marks = Vec::new();
        if s.one_way {
            marks.push("un sentido");
        }
        if s.single_lane {
            marks.push("un carril");
        }
        let arrow = if s.one_way { "→" } else { "↔" };
        let marks = if marks.is_empty() {
            String::new()
        } else {
            format!(" ({})", marks.join(", "))
        };
        format!(
            "{}: {} {arrow} {} · {:.1} m{marks}",
            s.id,
            s.from,
            s.to,
            t.length_m(s)
        )
    }));
    out
}
