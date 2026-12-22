//! Inventario y compras (ADR 0014): diente de sierra de (s, Q), ninguna orden doble en
//! camino, (R, S), fill rate con pedidos pendientes o perdidos, semilla y pedido a mano.

use jiff::Timestamp;

use super::Plant;
use crate::command::Command;
use crate::id::ElementId;
use crate::materials::InventoryCommand;
use crate::sequence::Distribution;
use crate::supply::{CustomerDemand, Policy, Rule, Safety, Supply, SupplyCommand, Terms};
use crate::test_support::{store_project, user};

const T0: Timestamp = Timestamp::UNIX_EPOCH;
const H: f64 = 3600.0;

fn id(s: &str) -> ElementId {
    ElementId::new(s)
}

/// Malta con demanda de `q` kg cada hora, el proveedor tarda `lead` días y hay `start` kg.
fn plant(rule: Option<Rule>, q: f64, lead: Distribution, start: f64, backorder: bool) -> Plant {
    let mut p = store_project();
    p.settings.store.inspection_required = false;
    p.supply = Supply {
        policies: rule
            .map(|rule| Policy {
                material_id: id("malta"),
                supplier_id: id("prov-1"),
                rule,
                demand_per_day: q * 24.0,
                demand_sd_per_day: 0.0,
                safety: Safety::Fixed(0.0),
                shelf_days: None,
            })
            .into_iter()
            .collect(),
        terms: vec![Terms {
            supplier_id: id("prov-1"),
            lead_days: lead,
            min_order: 0.0,
            multiple: 0.0,
            order_cost: 50.0,
        }],
        demand: vec![CustomerDemand {
            material_id: id("malta"),
            every_h: Distribution::Fixed(1.0),
            quantity: Distribution::Fixed(q),
            backorder,
        }],
        ..Supply::default()
    };
    let mut plant = Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"));
    if start > 0.0 {
        receive(&mut plant, start, "P-1");
    }
    plant
}

/// Entra aprobada (sin inspección en estas pruebas).
fn receive(p: &mut Plant, quantity: f64, lot: &str) {
    let c = Command::Inventory(InventoryCommand::Receive {
        material_id: id("malta"),
        supplier_id: id("prov-1"),
        document: "F-1".into(),
        supplier_lot: lot.into(),
        quantity,
        expires: None,
        location: "Bodega A".into(),
        order: None,
        unit_cost: None,
    });
    if let Err(e) = p.execute(c, user("operador"), T0) {
        panic!("{e}");
    }
}

fn run(p: &mut Plant, hours: f64) {
    for _ in 0..(hours * 60.0) as u32 {
        p.tick(60.0, Default::default(), T0);
        assert!(
            p.supply()
                .open()
                .filter(|o| o.material_id == id("malta"))
                .count()
                <= 1
        );
    }
}

#[test]
fn s_q_with_fixed_demand_and_lead_gives_the_expected_saw_tooth() {
    // 10 kg/h, entrega en 1 d: s = 240 kg. Se pide al pasar 26 pedidos y llega 24 h después,
    // cuando quedan 10 kg: el nivel va de 500 a 10 sin quiebre.
    let mut p = plant(
        Some(Rule::FixedQty { q: 500.0 }),
        10.0,
        Distribution::Fixed(1.0),
        500.0,
        false,
    );
    assert_eq!(
        p.project
            .supply
            .reorder_point(&p.project.supply.policies[0]),
        240.0
    );
    run(&mut p, 240.0);
    let m = p
        .supply()
        .material(&id("malta"))
        .cloned()
        .unwrap_or_default();
    assert_eq!((m.orders, m.cycles, m.cycles_ok, m.stockouts), (5, 4, 4, 0));
    assert_eq!(m.fill_rate(), 1.0);
    let levels: Vec<f64> = m.trace.iter().map(|(_, l)| *l).collect();
    let (lo, hi) = levels
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    assert_eq!((lo, hi), (10.0, 500.0));
    // Cada orden se colocó con la posición en 240 o menos y llegó 24 h después.
    for o in &p.supply().orders {
        if let Some(lot) = &o.lot {
            assert!((o.due_s - o.placed_s - 24.0 * H).abs() < 1e-6, "{lot}");
        }
    }
    assert!(p.log.all().iter().any(|e| {
        e.kind
            .describe(&e.source_id)
            .contains("Orden de compra OC-0001")
    }));
}

#[test]
fn no_second_order_while_one_is_in_transit() {
    // s = 240 × 5 = 1200: la posición sigue bajo s tras pedir 100, pero no se pide otra.
    let mut p = plant(
        Some(Rule::FixedQty { q: 100.0 }),
        10.0,
        Distribution::Fixed(5.0),
        500.0,
        false,
    );
    run(&mut p, 24.0 * 4.0);
    assert_eq!(p.supply().orders.len(), 1);
}

#[test]
fn periodic_review_orders_up_to_the_maximum() {
    let mut p = plant(
        Some(Rule::Periodic {
            every_days: 2.0,
            max: 600.0,
        }),
        10.0,
        Distribution::Fixed(0.5),
        100.0,
        false,
    );
    run(&mut p, 24.0 * 4.0 + 1.0);
    let o = &p.supply().orders;
    assert_eq!(o.len(), 3, "a las 0, 48 y 96 h");
    assert_eq!(o[0].quantity, 500.0);
    let m = p
        .supply()
        .material(&id("malta"))
        .cloned()
        .unwrap_or_default();
    // A las 48 h: llegaron 500 a las 12 h, pero a las 11 h ya no había (una venta perdida);
    // salieron 47 × 10 → posición 130, se piden 470. A las 96 h, 48 ventas → 480.
    assert_eq!((o[1].quantity, o[2].quantity), (470.0, 480.0));
    assert_eq!((m.lost, m.stockouts), (10.0, 1));
}

#[test]
fn fill_rate_with_lost_sales_and_with_backorders() {
    // 100 kg y pedidos de 30 kg cada hora, sin reposición: 30, 30, 30, 10 y nada.
    let mut p = plant(None, 30.0, Distribution::Fixed(1.0), 100.0, false);
    run(&mut p, 5.5);
    let m = p
        .supply()
        .material(&id("malta"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        (m.demanded, m.filled, m.lost, m.backlog),
        (150.0, 100.0, 50.0, 0.0)
    );
    assert!((m.fill_rate() - 2.0 / 3.0).abs() < 1e-12);
    assert_eq!(m.stockouts, 1);
    let mut p = plant(None, 30.0, Distribution::Fixed(1.0), 100.0, true);
    run(&mut p, 5.5);
    let m = p
        .supply()
        .material(&id("malta"))
        .cloned()
        .unwrap_or_default();
    assert_eq!((m.filled, m.backlog, m.lost), (100.0, 50.0, 0.0));
    // Lo que llega sale primero a lo pendiente.
    receive(&mut p, 100.0, "P-2");
    run(&mut p, 0.1);
    let m = p
        .supply()
        .material(&id("malta"))
        .cloned()
        .unwrap_or_default();
    assert_eq!((m.backlog, m.sold), (0.0, 150.0));
}

#[test]
fn the_same_seed_gives_the_same_orders() {
    let go = |seed: u64| {
        let mut p = plant(
            Some(Rule::UpTo { max: 700.0 }),
            10.0,
            Distribution::Triangular {
                min: 0.5,
                mode: 1.0,
                max: 3.0,
            },
            500.0,
            true,
        );
        p.project.settings.simulation.seed = seed;
        p.project.supply.demand[0].quantity = Distribution::Exponential { mean: 10.0 };
        run(&mut p, 24.0 * 8.0);
        let orders: Vec<(f64, f64)> = p
            .supply()
            .orders
            .iter()
            .map(|o| (o.quantity, o.due_s))
            .collect();
        (orders, p.supply().material(&id("malta")).cloned())
    };
    assert_eq!(go(7), go(7));
    assert_ne!(go(7).0, go(8).0);
}

#[test]
fn a_manual_order_needs_a_policy_and_the_permission() {
    let mut p = plant(
        Some(Rule::FixedQty { q: 200.0 }),
        10.0,
        Distribution::Fixed(1.0),
        500.0,
        false,
    );
    let order = |m: &str| {
        Command::Supply(SupplyCommand::Order {
            material_id: id(m),
            quantity: None,
        })
    };
    assert!(p.execute(order("lupulo"), user("supervisor"), T0).is_err());
    assert!(p.execute(order("malta"), user("invitado"), T0).is_err());
    let e = p
        .execute(order("malta"), user("supervisor"), T0)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        e.kind
            .describe(&e.source_id)
            .contains("200 kg de Malta pale"),
        "{}",
        e.kind.describe(&e.source_id)
    );
    assert_eq!(p.supply().on_order(&id("malta")), 200.0);
}

#[test]
fn holding_and_ordering_costs() {
    // 500 kg a $4 durante 24 h con 25 % anual: 500 × 4 × 0,25 × 24 / 8760.
    let mut p = plant(
        Some(Rule::FixedQty { q: 100.0 }),
        0.0,
        Distribution::Fixed(1.0),
        500.0,
        false,
    );
    p.project.costs.materials.push(crate::cost::StandardCost {
        material_id: id("malta"),
        per_unit: 4.0.into(),
    });
    p.reset_stats();
    run(&mut p, 24.0);
    let expected = 500.0 * 4.0 * 0.25 * 24.0 / 8760.0;
    let r = crate::stats::report(&p, None);
    let got = r.value("inv/malta/costo_mantener").unwrap_or(0.0);
    assert!((got - expected).abs() < 1e-9, "{got} {expected}");
    let execute = p.execute(
        Command::Supply(SupplyCommand::Order {
            material_id: id("malta"),
            quantity: Some(10.0),
        }),
        user("supervisor"),
        T0,
    );
    assert!(execute.is_ok());
    let c = crate::cost::run_cost(&p);
    let line = |s: &str| c.lines.iter().find(|l| l.subject == s).map(|l| l.amount);
    assert_eq!(line("Pedidos de Malta pale"), Some(50.0));
    assert!((line("Mantener Malta pale").unwrap_or(0.0) - expected).abs() < 1e-9);
}
