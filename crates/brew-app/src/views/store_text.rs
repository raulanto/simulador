//! Textos de almacén, lotes, KPIs y solicitudes que comparten la consola y los paneles.

use brew_core::kpi::Kpis;
use brew_core::{ElementId, Plant, Project};

use crate::app::session::clock;

pub fn material_name(p: &Project, id: &ElementId) -> String {
    p.inventory
        .material(id)
        .map_or(id.0.clone(), |m| m.name.clone())
}

pub fn unit(p: &Project, id: &ElementId) -> &'static str {
    p.inventory.material(id).map_or("", |m| m.unit.symbol())
}

/// Una línea por material: disponible, en almacén y punto de reorden.
pub fn stock_lines(p: &Project, only: Option<&ElementId>) -> Vec<String> {
    let inv = &p.inventory;
    inv.materials
        .iter()
        .filter(|m| only.is_none_or(|o| &m.id == o))
        .map(|m| {
            let u = m.unit.symbol();
            format!(
                "{} {} · disponible {} de {} {u} · reorden {} · {} lotes",
                m.code,
                m.name,
                qty(inv.available_of(&m.id)),
                qty(inv.on_hand_of(&m.id)),
                qty(m.reorder_point),
                inv.lots_of(&m.id).count()
            )
        })
        .collect()
}

pub fn lot_line(p: &Project, id: &ElementId) -> String {
    let inv = &p.inventory;
    let Some(l) = inv.lot(id) else {
        return id.0.clone();
    };
    let u = unit(p, &l.material_id);
    let expires = l
        .expires
        .map_or("sin caducidad".into(), |d| format!("caduca {d}"));
    let price = l.unit_cost.map_or(String::new(), |c| {
        format!(" · {} por {u}", p.costs.currency.format(c))
    });
    format!(
        "{} · {} · {} · {} {u} ({} libre) · {expires} · {} · en {}{price}",
        l.id,
        material_name(p, &l.material_id),
        l.supplier_lot,
        qty(inv.on_hand(&l.id)),
        qty(inv.available(&l.id)),
        l.status.label(),
        place(p, &l.id)
    )
}

/// «AP › Bodega A · R1»: almacén y camino de la ubicación actual del lote.
pub fn place(p: &Project, lot: &ElementId) -> String {
    let inv = &p.inventory;
    let Some(at) = inv.location_of(lot) else {
        return "—".into();
    };
    inv.warehouses
        .iter()
        .find(|w| w.locations.iter().any(|l| l.id == at))
        .map_or(at.0.clone(), |w| format!("{} › {}", w.code, w.path(&at)))
}

/// El lote de producción abierto, sus reservas y lo que falta para avanzar.
pub fn batch_lines(plant: &Plant) -> Vec<String> {
    let p = &plant.project;
    let Some(b) = p.open_batch() else {
        let last = p.batches.last().map_or(String::new(), |b| {
            format!(" Último: {} ({}).", b.code, b.status.label())
        });
        return vec![format!("No hay un lote abierto.{last}")];
    };
    let recipe = p.recipe(&b.recipe_id).map_or("?", |r| r.name.as_str());
    let mut out = vec![format!(
        "{} · {recipe} · desde t = {}",
        b.code,
        clock(b.started_s)
    )];
    for m in &p.inventory.materials {
        let picks = p.inventory.reserved_for(&b.id, &m.id);
        if !picks.is_empty() {
            let q: f64 = picks.iter().map(|x| x.quantity).sum();
            let lots: Vec<&str> = picks.iter().map(|x| x.lot_id.0.as_str()).collect();
            out.push(format!(
                "  reservado {:.3} {} de {} ({})",
                q,
                m.unit.symbol(),
                m.name,
                lots.join(", ")
            ));
        }
    }
    if let Some(why) = plant.stage_blocker() {
        out.push(format!("  para avanzar falta: {why}"));
    }
    out
}

/// `query` puede ser un lote de producción (B-0001), interno (L-0001) o del proveedor.
pub fn trace_lines(p: &Project, query: &str) -> Vec<String> {
    let inv = &p.inventory;
    if let Some(b) = p
        .batches
        .iter()
        .find(|b| b.code.eq_ignore_ascii_case(query) || b.id.0 == query)
    {
        let back = inv.trace_back(&b.id);
        if back.is_empty() {
            return vec![format!("{} aún no consumió material.", b.code)];
        }
        return back
            .iter()
            .map(|t| {
                let supplier = inv
                    .supplier(&t.supplier_id)
                    .map_or("?", |s| s.name.as_str());
                format!(
                    "{} ← {:.3} {} de {} · lote {} ({supplier})",
                    b.code,
                    t.quantity,
                    unit(p, &t.material_id),
                    material_name(p, &t.material_id),
                    t.supplier_lot,
                )
            })
            .collect();
    }
    let forward = inv.trace_forward(query);
    if forward.is_empty() {
        return vec![format!("Ningún lote de cerveza usó «{query}».")];
    }
    forward
        .iter()
        .map(|t| {
            let code = p
                .batch(&t.batch_id)
                .map_or(t.batch_id.0.as_str(), |b| b.code.as_str());
            format!(
                "{} ({}) → {:.3} {} en {code}",
                t.supplier_lot,
                t.lot_id,
                t.quantity,
                unit(p, &t.material_id)
            )
        })
        .collect()
}

pub fn kpi_lines(p: &Project, k: &Kpis) -> Vec<String> {
    let pct = |v: Option<f64>| v.map_or("sin dato".into(), |v| format!("{v:.1} %"));
    let mut out = vec![
        format!(
            "Rendimiento {} ({} de {:.1} L) · eficiencia de macerado {}",
            pct(k.yield_pct),
            k.liters.map_or("? L".into(), |l| format!("{l:.1} L")),
            k.expected_l,
            pct(k.mash_efficiency_pct)
        ),
        format!("Energía {:.2} kWh · {} alertas", k.energy_kwh, k.alerts),
    ];
    let times: Vec<String> = k
        .stage_times
        .iter()
        .map(|s| format!("{} {}", p.stage_code(s.stage), clock(s.seconds)))
        .collect();
    if !times.is_empty() {
        out.push(format!("Etapas: {}", times.join(" · ")));
    }
    for m in &k.materials {
        out.push(format!(
            "{}: {:.3} de {:.3} {}",
            material_name(p, &m.material_id),
            m.used,
            m.planned,
            unit(p, &m.material_id)
        ));
    }
    let down: Vec<String> = k
        .availability
        .iter()
        .filter(|a| a.ratio < 1.0)
        .map(|a| {
            let tag = p
                .equipment(&a.equipment_id)
                .map_or(a.equipment_id.0.as_str(), |e| e.tag.as_str());
            format!("{tag} {:.0} %", a.ratio * 100.0)
        })
        .collect();
    out.push(if down.is_empty() {
        "Disponibilidad: todo el equipo al 100 %".into()
    } else {
        format!("Disponibilidad: {}", down.join(" · "))
    });
    out
}

pub fn request_lines(plant: &Plant) -> Vec<String> {
    let p = &plant.project;
    plant
        .requests()
        .iter()
        .map(|r| {
            let tag = p
                .equipment(&r.equipment_id)
                .map_or(r.equipment_id.0.as_str(), |e| e.tag.as_str());
            let by = p.user(&r.by).map_or(r.by.0.as_str(), |u| u.name.as_str());
            format!(
                "{} · encender {tag} · pedido por {by} en t = {}",
                r.id,
                clock(r.sim_time_s)
            )
        })
        .collect()
}

/// Cantidad con hasta tres decimales, sin ceros de sobra: 37.5, 0.06, 500.
pub fn qty(v: f64) -> String {
    let s = format!("{:.3}", v + 0.0);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
