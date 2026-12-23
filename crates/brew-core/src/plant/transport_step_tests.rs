//! Nodo Transport y *picking* (ADR 0015): tiempo de viaje conocido, espera por vehículo,
//! sin ruta sale por «No», tres líneas en un viaje, división por capacidad, misma semilla
//! y sin nodos Transport todo igual con o sin red.

use super::run_tests::{T0, id};
use super::transport_tests::forklift;
use super::*;
use crate::sequence::{Distribution, Next, Sequence, Step, StepKind};
use crate::stats::{Report, report};
use crate::test_support::{store_project, user};
use crate::transport::Transport;
use crate::transport::tests::network;

/// Create (n entidades) → Transport (muelle → `to`, `lines` cargas de `qty`) → Dispose;
/// «No» va a un Record.
fn trips(n: u32, arrive: Distribution, to: &str, lines: u32, qty: f64) -> Sequence {
    let mut create = Step::new("c", StepKind::Create, "Pedido");
    create.params.count = n;
    create.params.interarrival = Some(arrive);
    create.next = Next::To(id("t"));
    let mut go = Step::new("t", StepKind::Transport, "Llevar");
    go.params.from_node = Some(id("muelle"));
    go.params.to_node = Some(id(to));
    go.params.count = lines;
    go.params.quantity = qty;
    go.next = Next::To(id("d"));
    go.fail_to = Some(id("r"));
    let mut out = Step::new("d", StepKind::Dispose, "Entregado");
    out.next = Next::End;
    let mut no = Step::new("r", StepKind::Record, "Sin viaje");
    no.next = Next::End;
    Sequence {
        id: id("sq-t"),
        name: "Viajes".into(),
        steps: vec![create, go, out, no],
        start: None,
    }
}

/// Un montacargas en el muelle con esa capacidad (0 = sin límite).
fn fleet(capacity: f64) -> Transport {
    let mut t = network();
    let mut v = forklift("MC-1", "muelle");
    v.capacity = capacity;
    t.vehicles = vec![v];
    t
}

fn run(seq: &Sequence, t: Transport, seed: u64) -> Plant {
    let mut p = store_project();
    p.settings.simulation.seed = seed;
    p.transport = t;
    p.sequences = vec![seq.clone()];
    let mut plant = Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"));
    let start = Command::StartSequence {
        sequence_id: seq.id.clone(),
    };
    assert!(plant.execute(start, user("supervisor"), T0).is_ok());
    let mut t = 0.0;
    while plant.run().is_some_and(|r| !r.status.is_over()) {
        plant.tick(1.0, Default::default(), T0);
        t += 1.0;
        assert!(t < 1e6, "no termina");
    }
    plant
}

fn rep(p: &Plant) -> Report {
    report(p, Some(&id("sq-t")))
}

fn get(r: &Report, key: &str) -> f64 {
    r.value(key).unwrap_or_else(|| panic!("falta {key}"))
}

#[test]
fn a_transport_step_takes_load_travel_and_unload() {
    let p = run(
        &trips(1, Distribution::Fixed(1.0), "almacen", 1, 1.0),
        fleet(0.0),
        1,
    );
    let r = rep(&p);
    // 10 s cargando, 60 m a 2 m/s y 10 s descargando: 50 s en el paso; el vehículo ya
    // estaba en el muelle, así que casi no espera.
    assert!((get(&r, "paso/t/proceso") - 50.0).abs() <= 1.0, "{r:?}");
    assert!(get(&r, "cola/t/espera") <= 1.0);
    assert_eq!(get(&r, "paso/d/entradas"), 1.0);
    assert_eq!(p.transport().delivered, 1);
}

#[test]
fn the_second_entity_waits_for_the_vehicle() {
    // Capacidad 1 y cargas de 1: no caben juntas. La segunda espera el viaje de la primera
    // (50 s) y el regreso vacío (60 m a 1 m/s).
    let p = run(
        &trips(2, Distribution::Fixed(0.0), "almacen", 1, 1.0),
        fleet(1.0),
        1,
    );
    let r = rep(&p);
    assert!(get(&r, "cola/t/espera_max") >= 105.0, "{r:?}");
    assert!((get(&r, "paso/t/proceso") - 50.0).abs() <= 1.0);
    assert_eq!(get(&r, "trn/flota/viajes_ahorrados"), 0.0);
    assert_eq!(get(&r, "paso/d/entradas"), 2.0);
}

#[test]
fn no_route_or_no_vehicle_leaves_by_no() {
    let p = run(
        &trips(1, Distribution::Fixed(1.0), "nada", 1, 1.0),
        fleet(0.0),
        1,
    );
    let r = rep(&p);
    assert_eq!(
        (get(&r, "paso/r/entradas"), get(&r, "paso/d/entradas")),
        (1.0, 0.0)
    );
    assert!(p.transport().jobs.is_empty());
    let p = run(
        &trips(1, Distribution::Fixed(1.0), "almacen", 1, 1.0),
        network(),
        1,
    );
    assert_eq!(get(&rep(&p), "paso/r/entradas"), 1.0);
    // Y sin red, igual.
    let p = run(
        &trips(1, Distribution::Fixed(1.0), "almacen", 1, 1.0),
        Transport::default(),
        1,
    );
    assert_eq!(get(&rep(&p), "paso/r/entradas"), 1.0);
}

#[test]
fn three_lines_go_in_one_trip() {
    let p = run(
        &trips(1, Distribution::Fixed(1.0), "almacen", 3, 25.0),
        fleet(100.0),
        1,
    );
    let r = rep(&p);
    let v = &p.transport().vehicles[0];
    assert_eq!((v.trips, p.transport().loads), (1, 3));
    assert_eq!(get(&r, "trn/flota/cargas_por_viaje"), 3.0);
    assert_eq!(get(&r, "trn/flota/viajes_ahorrados"), 2.0);
    assert!((get(&r, "paso/t/proceso") - 50.0).abs() <= 1.0);
}

#[test]
fn what_does_not_fit_goes_in_another_trip() {
    // 3 × 40 = 120 en un vehículo de 100: 80 en el primer viaje y 40 en el segundo.
    let p = run(
        &trips(1, Distribution::Fixed(1.0), "almacen", 3, 40.0),
        fleet(100.0),
        1,
    );
    let r = rep(&p);
    assert_eq!(
        (p.transport().vehicles[0].trips, p.transport().loads),
        (2, 3)
    );
    assert_eq!(get(&r, "trn/flota/viajes_ahorrados"), 1.0);
    assert_eq!(get(&r, "trn/flota/cargas_por_viaje"), 1.5);
    // La entidad espera vehículo hasta que recogen la última carga: el segundo viaje sale
    // tras el primero (50 s) y el regreso vacío (60 s); luego viaja 50 s.
    assert!(get(&r, "cola/t/espera") >= 105.0, "{r:?}");
    assert!((get(&r, "paso/t/proceso") - 50.0).abs() <= 1.0);
}

#[test]
fn same_seed_same_trips_and_without_transport_nodes_the_network_changes_nothing() {
    let seq = trips(
        20,
        Distribution::Exponential { mean: 40.0 },
        "almacen",
        2,
        30.0,
    );
    let (a, b) = (run(&seq, fleet(100.0), 7), run(&seq, fleet(100.0), 7));
    assert_eq!(a.transport(), b.transport());
    assert_eq!(rep(&a), rep(&b));
    // Una secuencia sin Transport da lo mismo con red y sin ella.
    let mut plain = seq.clone();
    plain.steps[0].next = Next::To(id("d"));
    let (with, without) = (
        run(&plain, fleet(100.0), 7),
        run(&plain, Transport::default(), 7),
    );
    assert_eq!(get(&rep(&with), "paso/d/entradas"), 20.0);
    assert_eq!(
        get(&rep(&with), "ent/Pedido/lead"),
        get(&rep(&without), "ent/Pedido/lead")
    );
}
