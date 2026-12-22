//! «inventario [MATERIAL]» y «compras [pedir MATERIAL [CANTIDAD]]» (ADR 0014).

use super::{ConsoleError, Request};
use crate::command::Command;
use crate::formula::{parse_number, plain};
use crate::id::ElementId;
use crate::plant::Plant;
use crate::supply::SupplyCommand;

pub(super) fn parse_inventory(rest: &[&str]) -> Result<Request, ConsoleError> {
    Ok(Request::Inventory(
        (!rest.is_empty()).then(|| rest.join(" ")),
    ))
}

pub(super) fn parse_purchases(rest: &[&str]) -> Result<Request, ConsoleError> {
    let order = |m: &str, quantity| {
        Ok(Request::Run(Command::Supply(SupplyCommand::Order {
            material_id: ElementId::new(m),
            quantity,
        })))
    };
    match rest {
        [] => Ok(Request::Purchases),
        ["pedir", m] => order(m, None),
        ["pedir", m, q] => match parse_number(q) {
            Some(q) => order(m, Some(q)),
            None => Err(ConsoleError::Invalid((*q).into())),
        },
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

fn round(v: f64) -> String {
    plain((v * 100.0).round() / 100.0)
}

/// Nivel, punto de reorden, cobertura y servicio de cada material con política o demanda, o
/// de uno (por id, código o nombre).
pub fn inventory_answer(plant: &Plant, which: Option<&str>) -> Vec<String> {
    let p = &plant.project;
    let s = &p.supply;
    let picked = |m: &&crate::materials::Material| match which {
        None => s.policy(&m.id).is_some() || s.demand.iter().any(|d| d.material_id == m.id),
        Some(w) => {
            let w = w.to_lowercase();
            m.id.0.to_lowercase() == w || m.code.to_lowercase() == w || m.name.to_lowercase() == w
        }
    };
    let rows: Vec<String> = p
        .inventory
        .materials
        .iter()
        .filter(picked)
        .map(|m| {
            let u = m.unit.symbol();
            let run = plant.supply().material(&m.id).cloned().unwrap_or_default();
            let level = p.inventory.available_of(&m.id);
            let policy = s.policy(&m.id).map_or("sin política".to_string(), |pol| {
                format!(
                    "{} · reorden {} {u} (seguridad {}) · posición {} {u}",
                    pol.rule.label(),
                    round(s.reorder_point(pol)),
                    round(s.safety_stock(pol)),
                    round(plant.inventory_position(&m.id))
                )
            });
            let cover = s
                .policy(&m.id)
                .filter(|pol| pol.demand_per_day > 0.0)
                .map_or(String::new(), |pol| {
                    format!(" · cobertura {} d", round(level / pol.demand_per_day))
                });
            format!(
                "{}: {} {u} disponibles · {policy}{cover} · en camino {} {u} · fill rate {:.1} % \
                 · servicio de ciclo {:.1} % · {} quiebres · pendiente {} · perdido {}",
                m.name,
                round(level),
                round(plant.supply().on_order(&m.id)),
                100.0 * run.fill_rate(),
                100.0 * run.cycle_service(),
                run.stockouts,
                round(run.backlog),
                round(run.lost)
            )
        })
        .collect();
    if rows.is_empty() {
        return vec![match which {
            Some(w) => format!("No hay material «{w}»."),
            None => "Ningún material tiene política de compra ni demanda.".into(),
        }];
    }
    rows
}

/// Órdenes de compra: en camino, recibidas y rechazadas.
pub fn purchases_answer(plant: &Plant) -> Vec<String> {
    let p = &plant.project;
    let orders = &plant.supply().orders;
    if orders.is_empty() {
        return vec!["No hay órdenes de compra en esta corrida.".into()];
    }
    orders
        .iter()
        .map(|o| {
            let m = p.inventory.material(&o.material_id);
            let name = m.map_or(o.material_id.0.clone(), |m| m.name.clone());
            let u = m.map_or("", |m| m.unit.symbol());
            let state = match (&o.lot, &o.refused) {
                (Some(l), _) => format!("recibida como {l}"),
                (_, Some(why)) => format!("rechazada: {why}"),
                _ => format!(
                    "en camino, llega en {} d",
                    round(((o.due_s - plant.sim_time_s) / 86_400.0).max(0.0))
                ),
            };
            format!("{}: {} {u} de {name} · {state}", o.id, round(o.quantity))
        })
        .collect()
}
