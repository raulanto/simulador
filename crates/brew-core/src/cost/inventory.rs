//! Costo de pedir y de mantener inventario de la corrida (ADR 0014).

use super::Concept;
use super::compute::Ctx;
use crate::plant::Plant;

/// Pedidos y costo de mantener de cada material con política (ADR 0014).
pub(super) fn inventory(c: &mut Ctx, plant: &Plant, hours: f64) {
    let p = &plant.project;
    for pol in &p.supply.policies {
        let name = p
            .inventory
            .material(&pol.material_id)
            .map_or(pol.material_id.0.clone(), |m| m.name.clone());
        let orders = plant
            .supply()
            .material(&pol.material_id)
            .map_or(0, |m| m.orders);
        let per = p
            .supply
            .terms(&pol.supplier_id)
            .map_or(0.0, |t| t.order_cost);
        let detail = format!("{orders} × {}", c.money(per));
        c.line(
            Concept::Inventory,
            format!("Pedidos de {name}"),
            f64::from(orders) * per,
            detail,
        );
        let mean = plant
            .stats()
            .materials
            .get(&pol.material_id)
            .map_or(0.0, |m| m.level.mean());
        let price = crate::stats::unit_price(p, &pol.material_id);
        let detail = format!(
            "{mean:.2} promedio × {} × {} % anual × {hours:.2} h",
            c.money(price),
            p.supply.holding_pct_year
        );
        let amount = crate::stats::holding_cost(p, &pol.material_id, mean, hours);
        c.line(
            Concept::Inventory,
            format!("Mantener {name}"),
            amount,
            detail,
        );
    }
}
