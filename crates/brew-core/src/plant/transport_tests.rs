//! Transporte en la planta (ADR 0015): tiempo de viaje conocido, carril único que bloquea,
//! utilización, batería, falla del equipo, recepción con viaje, sin red igual que antes y
//! misma semilla.

use jiff::Timestamp;

use super::Plant;
use crate::command::Command;
use crate::id::ElementId;
use crate::transport::tests::network;
use crate::transport::{Battery, Transport, TransportCommand, Vehicle, VehicleKind};

const T0: Timestamp = Timestamp::UNIX_EPOCH;

fn id(s: &str) -> ElementId {
    ElementId::new(s)
}

/// 1 m/s vacío, 2 m/s cargado, 10 s para cargar y 10 para descargar.
pub(crate) fn forklift(name: &str, home: &str) -> Vehicle {
    Vehicle {
        id: id(name),
        name: name.into(),
        kind: VehicleKind::Forklift,
        home: id(home),
        speed_loaded: 2.0,
        speed_empty: 1.0,
        capacity: 0.0,
        load_s: 10.0,
        unload_s: 10.0,
        battery: None,
        equipment_id: None,
        cost_per_h: 100.0,
        cost_per_km: 10.0,
    }
}

fn plant(t: Transport) -> Plant {
    let mut p = crate::test_support::project();
    p.transport = t;
    Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"))
}

fn trip(p: &mut Plant, from: &str, to: &str) {
    let c = Command::Transport(TransportCommand::Trip {
        from: id(from),
        to: id(to),
        what: "tarima".into(),
    });
    if let Err(e) = p.execute(c, crate::test_support::user("supervisor"), T0) {
        panic!("{e}")
    }
}

fn run(p: &mut Plant, seconds: u32) {
    for _ in 0..seconds {
        p.tick(1.0, Default::default(), T0);
    }
}

#[test]
fn a_trip_takes_load_travel_and_unload_on_the_shortest_route() {
    let mut t = network();
    t.vehicles = vec![forklift("MC-1", "muelle")];
    let mut p = plant(t);
    trip(&mut p, "muelle", "almacen");
    // 10 s cargando, 60 m a 2 m/s y 10 s descargando: 50 s.
    run(&mut p, 49);
    assert_eq!(p.transport().delivered, 0);
    run(&mut p, 1);
    assert_eq!(p.transport().delivered, 1);
    let v = &p.transport().vehicles[0];
    assert_eq!((v.trips, v.empty_trips, v.distance_m), (1, 0, 60.0));
    assert_eq!(v.at, id("almacen"));
    // Utilización: 50 s ocupado en 100 s.
    run(&mut p, 50);
    let v = &p.transport().vehicles[0];
    assert_eq!(v.busy_s / p.sim_time_s, 0.5);
    // De regreso va vacío 60 m a 1 m/s antes de cargar: viaje vacío.
    trip(&mut p, "muelle", "almacen");
    run(&mut p, 110);
    let v = &p.transport().vehicles[0];
    assert_eq!((v.trips, v.empty_trips, v.empty_s), (2, 1, 60.0));
}

#[test]
fn a_single_lane_segment_holds_the_second_vehicle() {
    let mut t = network();
    t.segments[2].single_lane = true;
    t.vehicles = vec![forklift("MC-1", "muelle"), forklift("MC-2", "almacen")];
    let mut p = plant(t);
    trip(&mut p, "muelle", "almacen");
    trip(&mut p, "almacen", "muelle");
    run(&mut p, 200);
    let v = &p.transport().vehicles;
    assert_eq!(p.transport().delivered, 2);
    // Los dos cargan a la vez; el primero toma el carril 30 s y el otro espera en su nodo.
    assert_eq!(v[0].congestion_s, 0.0);
    assert_eq!(v[1].congestion_s, 30.0);
    assert!(p.transport().lanes.values().all(|l| l.holder.is_none()));
}

#[test]
fn an_agv_goes_to_charge_and_a_broken_vehicle_waits() {
    let mut t = network();
    let mut agv = forklift("AGV-1", "muelle");
    agv.kind = VehicleKind::Agv;
    agv.battery = Some(Battery {
        autonomy_min: 1.0,
        charge_min: 2.0,
        low_pct: 60.0,
        charger: id("cruce"),
    });
    t.vehicles = vec![agv];
    let mut p = plant(t);
    trip(&mut p, "muelle", "almacen");
    run(&mut p, 50);
    let v = &p.transport().vehicles[0];
    // 30 s andando de 60 s de autonomía: queda en 50 % y se va a cargar.
    assert!((v.battery_pct - 50.0).abs() < 1e-6);
    assert_eq!(v.state, crate::transport::VehicleState::ToCharger);
    run(&mut p, 200);
    let v = &p.transport().vehicles[0];
    assert!(v.charge_s > 0.0 && v.battery_pct == 100.0);
}

#[test]
fn without_a_network_nothing_travels_and_the_same_seed_repeats() {
    let mut p = plant(Transport::default());
    let c = Command::Transport(TransportCommand::Trip {
        from: id("muelle"),
        to: id("almacen"),
        what: "x".into(),
    });
    assert!(
        p.execute(c, crate::test_support::user("supervisor"), T0)
            .is_err()
    );
    run(&mut p, 10);
    assert!(p.transport().jobs.is_empty());
    let go = || {
        let mut t = network();
        t.segments[2].single_lane = true;
        t.vehicles = vec![forklift("MC-1", "muelle"), forklift("MC-2", "cruce")];
        let mut p = plant(t);
        for _ in 0..5 {
            trip(&mut p, "muelle", "almacen");
            trip(&mut p, "almacen", "cruce");
        }
        run(&mut p, 2000);
        p.transport().clone()
    };
    let a = go();
    assert_eq!(a.delivered, 10);
    assert_eq!(a, go());
}

#[test]
fn a_vehicle_whose_equipment_fails_waits_until_repaired() {
    let mut t = network();
    let mut v = forklift("MC-1", "muelle");
    v.equipment_id = Some(id("tk-101"));
    t.vehicles = vec![v];
    let mut p = plant(t);
    let fail = |p: &mut Plant, s| {
        if let Some(e) = p
            .project
            .equipment
            .iter_mut()
            .find(|e| e.id == id("tk-101"))
        {
            e.state = s;
        }
    };
    fail(&mut p, crate::equipment::EquipmentState::Fault);
    trip(&mut p, "muelle", "almacen");
    run(&mut p, 100);
    assert_eq!(p.transport().delivered, 0);
    assert_eq!(p.transport().vehicles[0].label(), "Fuera de servicio");
    fail(&mut p, crate::equipment::EquipmentState::Off);
    run(&mut p, 50);
    assert_eq!(p.transport().delivered, 1);
    assert_eq!(p.transport().vehicles[0].down_s, 100.0);
}

#[test]
fn a_purchase_order_is_received_when_its_trip_ends() {
    use crate::supply::{Policy, Rule, Safety, Supply, SupplyCommand, Terms};
    use crate::transport::{MoveKind, MoveRule};
    let mut p = crate::test_support::store_project();
    p.settings.store.inspection_required = false;
    p.supply = Supply {
        policies: vec![Policy {
            material_id: id("malta"),
            supplier_id: id("prov-1"),
            rule: Rule::FixedQty { q: 100.0 },
            demand_per_day: 0.0,
            demand_sd_per_day: 0.0,
            safety: Safety::Fixed(0.0),
            shelf_days: None,
        }],
        terms: vec![Terms {
            supplier_id: id("prov-1"),
            lead_days: crate::sequence::Distribution::Fixed(0.0),
            min_order: 0.0,
            multiple: 0.0,
            order_cost: 0.0,
        }],
        ..Supply::default()
    };
    let mut t = network();
    t.vehicles = vec![forklift("MC-1", "muelle")];
    t.moves = vec![MoveRule {
        kind: MoveKind::Receipt,
        from: id("muelle"),
        to: id("almacen"),
        conveyor: None,
        vehicle_kind: None,
        location: String::new(),
    }];
    p.transport = t;
    let mut p = Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"));
    let c = Command::Supply(SupplyCommand::Order {
        material_id: id("malta"),
        quantity: Some(100.0),
    });
    if let Err(e) = p.execute(c, crate::test_support::user("supervisor"), T0) {
        panic!("{e}")
    }
    // La revisión es cada minuto: llega al muelle y viaja 50 s antes de entrar.
    run(&mut p, 60);
    assert!(p.supply().orders[0].moving && p.supply().orders[0].lot.is_none());
    run(&mut p, 60);
    assert!(p.supply().orders[0].lot.is_some());
    assert!(p.project.inventory.available_of(&id("malta")) >= 100.0);
}
