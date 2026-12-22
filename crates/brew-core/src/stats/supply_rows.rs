//! Filas de inventario y compras (ADR 0014) de cada material con política o demanda: nivel de
//! servicio, quiebres, órdenes, pendientes, cobertura, rotación y costo de mantener y pedir.

use super::report::{Category, Report};
use crate::cost::Rate;
use crate::id::ElementId;
use crate::plant::Plant;
use crate::project::Project;

const YEAR_H: f64 = 8_760.0;

/// Precio por unidad para valuar el inventario: el promedio de sus lotes con precio, si no el
/// costo estándar numérico, si no 0.
pub fn unit_price(p: &Project, material: &ElementId) -> f64 {
    let prices: Vec<f64> = p
        .inventory
        .lots_of(material)
        .filter_map(|l| l.unit_cost)
        .collect();
    if !prices.is_empty() {
        return prices.iter().sum::<f64>() / prices.len() as f64;
    }
    match p.costs.standard(material) {
        Some(Rate::Value(v)) => *v,
        _ => 0.0,
    }
}

/// Costo de mantener: nivel promedio × precio × % anual × horas medidas / 8760.
pub fn holding_cost(p: &Project, material: &ElementId, mean_level: f64, hours: f64) -> f64 {
    mean_level * unit_price(p, material) * p.supply.holding_pct_year / 100.0 * hours / YEAR_H
}

pub(super) fn rows(r: &mut Report, plant: &Plant) {
    let p = &plant.project;
    let s = &p.supply;
    let hours = plant.stats().time_s / 3600.0;
    let days = hours / 24.0;
    let c = Category::Inventory;
    for m in &p.inventory.materials {
        let policy = s.policy(&m.id);
        if policy.is_none() && !s.demand.iter().any(|d| d.material_id == m.id) {
            continue;
        }
        let run = plant.supply().material(&m.id).cloned().unwrap_or_default();
        let mean = plant
            .stats()
            .materials
            .get(&m.id)
            .map_or(0.0, |x| x.level.mean());
        let (id, name, unit) = (m.id.0.as_str(), m.name.as_str(), m.unit.symbol());
        let available = p.inventory.available_of(&m.id);
        // Salidas por día: lo vendido más lo consumido en la corrida (o lo que dice la política).
        let used = run.sold + consumed(plant, &m.id);
        let per_day = if days > 0.0 && used > 0.0 {
            used / days
        } else {
            policy.map_or(0.0, |p| p.demand_per_day)
        };
        r.push(
            c,
            id,
            name,
            ("Fill rate", "fill_rate", "%"),
            100.0 * run.fill_rate(),
        );
        r.push(
            c,
            id,
            name,
            ("Nivel de servicio de ciclo", "servicio_ciclo", "%"),
            100.0 * run.cycle_service(),
        );
        r.push(
            c,
            id,
            name,
            ("Quiebres de stock", "quiebres", ""),
            f64::from(run.stockouts),
        );
        r.push(
            c,
            id,
            name,
            ("Órdenes de compra", "ordenes", ""),
            f64::from(run.orders),
        );
        r.push(
            c,
            id,
            name,
            ("En camino", "en_camino", unit),
            plant.supply().on_order(&m.id),
        );
        r.push(
            c,
            id,
            name,
            ("Pedidos pendientes", "pendiente", unit),
            run.backlog,
        );
        r.push(c, id, name, ("Ventas perdidas", "perdido", unit), run.lost);
        r.push(
            c,
            id,
            name,
            ("Días de cobertura", "cobertura", "d"),
            if per_day > 0.0 {
                available / per_day
            } else {
                0.0
            },
        );
        r.push(
            c,
            id,
            name,
            ("Rotación", "rotacion", ""),
            if mean > 0.0 { used / mean } else { 0.0 },
        );
        if let Some(pol) = policy {
            r.push(
                c,
                id,
                name,
                ("Punto de reorden", "reorden", unit),
                s.reorder_point(pol),
            );
            r.push(
                c,
                id,
                name,
                ("Stock de seguridad", "seguridad", unit),
                s.safety_stock(pol),
            );
        }
        r.push(
            c,
            id,
            name,
            ("Costo de mantener", "costo_mantener", "$"),
            holding_cost(p, &m.id, mean, hours),
        );
        let per_order = policy
            .and_then(|pol| s.terms(&pol.supplier_id))
            .map_or(0.0, |t| t.order_cost);
        r.push(
            c,
            id,
            name,
            ("Costo de pedir", "costo_pedir", "$"),
            f64::from(run.orders) * per_order,
        );
    }
    // WIP: lo que espera en los transportadores del envasado.
    let line = plant.packaging();
    if !line.stations.is_empty() {
        let wip: f64 = line.stations.iter().map(|st| f64::from(st.buffer)).sum();
        r.push(
            c,
            "wip",
            "En proceso",
            ("En transportadores", "transportadores", "u"),
            wip,
        );
    }
}

/// Lo que salió a etapas en la corrida medida (consumos).
fn consumed(plant: &Plant, material: &ElementId) -> f64 {
    let inv = &plant.project.inventory;
    let from = plant.sim_time_s - plant.stats().time_s;
    inv.movements()
        .iter()
        .filter(|m| m.sim_time_s >= from && m.kind == crate::materials::MovementKind::Consumption)
        .filter(|m| m.reason != "Venta a cliente")
        .filter(|m| {
            inv.lot(&m.lot_id)
                .is_some_and(|l| &l.material_id == material)
        })
        .map(|m| m.quantity)
        .sum()
}
