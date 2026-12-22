//! Línea de envasado (ADR 0013): insumos por botella, producto terminado trazable en los dos
//! sentidos, transportadores que bloquean y dejan sin material, turnos y costo por botella.

use jiff::Timestamp;

use super::Plant;
use crate::command::{Command, CommandError};
use crate::equipment::{EquipmentKind, EquipmentState};
use crate::id::ElementId;
use crate::manufacturing::{Calendar, Cause, pareto};
use crate::materials::{InventoryCommand, Material, MaterialKind, MaterialUnit, MovementKind};
use crate::packaging::{LineState, Packaging, PackagingCommand, Role, Station};
use crate::production::BatchCommand;
use crate::stage::Stage;
use crate::test_support::{equipment, stock, store_project, user};

const T0: Timestamp = Timestamp::UNIX_EPOCH;
const PACK: [&str; 4] = ["botella", "tapa", "etiqueta", "caja"];

/// Lo que sigue apartado para el lote de los insumos del envasado.
fn still_reserved(p: &Plant) -> f64 {
    let batch = &p.project.batches[0].id;
    let inv = &p.project.inventory;
    inv.lots
        .iter()
        .filter(|l| PACK.contains(&l.material_id.0.as_str()))
        .map(|l| inv.reserved(&l.id, Some(batch)))
        .sum()
}

fn id(s: &str) -> ElementId {
    ElementId::new(s)
}

fn station(e: &str, role: Role, rate: f64, buffer: u32) -> Station {
    Station {
        equipment_id: id(e),
        role,
        rate_per_min: rate,
        heads: 0,
        reject_pct: 0.0,
        buffer,
        setup_min: 0.0,
    }
}

/// Enjuagadora, llenadora, tapadora, etiquetadora y encajonadora de 2 botellas por caja.
fn plant(stations: Vec<Station>) -> Plant {
    let mut p = store_project();
    for s in &stations {
        p.equipment.push(equipment(
            &s.equipment_id.0,
            EquipmentKind::Generic,
            EquipmentState::Off,
            Vec::new(),
        ));
    }
    let piece = |m: &str, kind| Material {
        id: id(m),
        code: m.to_uppercase(),
        name: m.into(),
        kind,
        unit: MaterialUnit::Piece,
        reorder_point: 0.0,
        supplier_id: Some(id("prov-1")),
        class: None,
    };
    p.inventory.materials.extend([
        piece("botella", MaterialKind::Bottle),
        piece("tapa", MaterialKind::Cap),
        piece("etiqueta", MaterialKind::Label),
        piece("caja", MaterialKind::Case),
        piece("cerveza", MaterialKind::Packaged),
    ]);
    p.packaging = Packaging {
        bottle_ml: 500.0,
        fill_sd_ml: 0.0,
        min_fill_ml: 490.0,
        case_size: 2,
        bottle_id: Some(id("botella")),
        cap_id: Some(id("tapa")),
        label_id: Some(id("etiqueta")),
        case_id: Some(id("caja")),
        product_id: Some(id("cerveza")),
        location: "Andén".into(),
        stations,
        ..Packaging::default()
    };
    let mut plant = Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"));
    for (m, q) in [("malta", 5.0), ("lupulo", 0.06), ("levadura", 1.0)] {
        stock(&mut plant, m, q, None, &format!("{m}-prov"));
    }
    for m in PACK {
        stock(&mut plant, m, 100.0, None, &format!("{m}-prov"));
    }
    let batch = plant.execute(
        Command::Batch(BatchCommand::Create {
            recipe_id: id("pale-ale"),
        }),
        user("supervisor"),
        T0,
    );
    assert!(batch.is_ok(), "{batch:?}");
    let forced = plant.execute(
        Command::ForceStage {
            stage: Stage::E8ReadyForPackaging,
        },
        user("supervisor"),
        T0,
    );
    assert!(forced.is_ok(), "{forced:?}");
    plant
}

fn line() -> Vec<Station> {
    vec![
        station("rn", Role::Rinser, 120.0, 10),
        station("fl", Role::Filler, 60.0, 10),
        station("cp", Role::Capper, 60.0, 10),
        station("lb", Role::Labeler, 60.0, 10),
        station("ck", Role::CasePacker, 60.0, 0),
    ]
}

fn start(p: &mut Plant, liters: f64) -> Result<ElementId, CommandError> {
    p.execute(
        Command::Packaging(PackagingCommand::Start {
            liters: Some(liters),
        }),
        user("supervisor"),
        T0,
    )
    .map(|e| e.source_id.clone())
}

fn run(p: &mut Plant, seconds: u32) {
    for _ in 0..seconds {
        p.tick(1.0, Default::default(), T0);
    }
}

fn consumed(p: &Plant, material: &str) -> f64 {
    let inv = &p.project.inventory;
    inv.movements()
        .iter()
        .filter(|m| m.kind == MovementKind::Consumption)
        .filter(|m| {
            inv.lot(&m.lot_id)
                .is_some_and(|l| l.material_id.0 == material)
        })
        .map(|m| m.quantity)
        .sum()
}

#[test]
fn inputs_per_bottle_and_finished_goods_traced_both_ways() {
    let mut p = plant(line());
    assert!(start(&mut p, 5.0).is_ok());
    assert_eq!(p.packaging().planned, 10);
    run(&mut p, 120);
    let r = p.packaging();
    assert_eq!(r.state, LineState::Done);
    assert_eq!((r.bottles, r.cases, r.rejected), (10, 5, 0));
    for m in ["botella", "tapa", "etiqueta"] {
        assert_eq!(consumed(&p, m), 10.0, "{m}");
    }
    assert_eq!(consumed(&p, "caja"), 5.0);
    assert!(still_reserved(&p) < 1e-9);
    let batch = p.project.batches[0].id.clone();
    let inv = &p.project.inventory;
    // Hacia atrás: el producto terminado sale del lote, y el lote lleva las botellas del
    // proveedor.
    let made = inv.produced_from(&batch);
    assert_eq!(made.len(), 1);
    assert_eq!(inv.on_hand(&made[0].id), 10.0);
    assert_eq!(made[0].location, "Andén");
    let back = inv.trace_back(&batch);
    assert!(
        back.iter()
            .any(|t| t.supplier_lot == "botella-prov" && t.quantity == 10.0)
    );
    // Hacia adelante: del lote de botellas del proveedor al producto terminado.
    let forward = inv.trace_forward("botella-prov");
    assert_eq!(forward.len(), 1);
    let finished = inv.produced_from(&forward[0].batch_id);
    assert_eq!(finished[0].id, made[0].id);
    // Las máquinas cuentan sus piezas para el OEE y se apagan al terminar.
    assert_eq!(
        p.manufacturing().machine(&id("fl")).map(|m| m.total),
        Some(10)
    );
    assert_eq!(
        p.project.equipment(&id("fl")).map(|e| e.state),
        Some(EquipmentState::Off)
    );
}

#[test]
fn conveyors_block_upstream_and_starve_downstream() {
    let mut p = plant(vec![
        station("fl", Role::Filler, 120.0, 3),
        station("cp", Role::Capper, 20.0, 3),
        station("lb", Role::Labeler, 120.0, 0),
    ]);
    assert!(start(&mut p, 10.0).is_ok());
    run(&mut p, 30);
    // La tapadora lenta llena el transportador: la llenadora queda bloqueada y la
    // etiquetadora, sin botellas.
    assert_eq!(p.packaging().stations[0].buffer, 3);
    let mfg = p.manufacturing();
    assert_eq!(
        mfg.machine(&id("fl")).and_then(|m| m.down),
        Some(Cause::Blocked)
    );
    assert_eq!(
        mfg.machine(&id("lb")).and_then(|m| m.down),
        Some(Cause::Starved)
    );
    assert_eq!(mfg.machine(&id("cp")).and_then(|m| m.down), None);
    run(&mut p, 60);
    let r = p.packaging();
    assert_eq!(r.state, LineState::Done);
    assert_eq!(r.bottles, 20);
    let mfg = p.manufacturing();
    let rows = pareto(&mfg.downtime, 0.0, p.sim_time_s, Some(&id("fl")));
    assert!(
        rows.iter()
            .any(|x| x.cause == Cause::Blocked && x.hours > 0.0)
    );
    let rows = pareto(&mfg.downtime, 0.0, p.sim_time_s, Some(&id("lb")));
    assert!(
        rows.iter()
            .any(|x| x.cause == Cause::Starved && x.hours > 0.0)
    );
}

#[test]
fn a_machine_off_shift_holds_the_line() {
    let mut p = plant(line());
    let mut m = p.project.manufacturing.clone();
    let mut cal = Calendar::office(id("cal-1"), "Nunca");
    // Solo domingos; la corrida empieza el lunes.
    cal.days = [false, false, false, false, false, false, true];
    cal.members = vec![id("fl")];
    m.calendars.push(cal);
    let saved = p.execute(
        Command::Edit(crate::command::EditCommand::SetManufacturing {
            manufacturing: Box::new(m),
        }),
        user("supervisor"),
        T0,
    );
    assert!(saved.is_ok(), "{saved:?}");
    assert!(start(&mut p, 5.0).is_ok());
    run(&mut p, 120);
    assert_eq!(
        p.project.equipment(&id("fl")).map(|e| e.state),
        Some(EquipmentState::OffShift)
    );
    let r = p.packaging();
    assert_eq!(r.state, LineState::Running);
    assert_eq!(r.bottles, 0);
    // La enjuagadora llena su transportador y se bloquea.
    assert_eq!(r.stations[0].buffer, 10);
}

#[test]
fn cost_per_bottle_and_per_case() {
    let mut p = plant(line());
    let received = p.execute(
        Command::Inventory(InventoryCommand::Receive {
            material_id: id("tapa"),
            supplier_id: id("prov-1"),
            document: "F-2".into(),
            supplier_lot: "tapa-cara".into(),
            quantity: 0.0001,
            expires: None,
            location: "Bodega A".into(),
            order: None,
            unit_cost: Some(1.0),
        }),
        user("supervisor"),
        T0,
    );
    assert!(received.is_ok(), "{received:?}");
    assert!(start(&mut p, 5.0).is_ok());
    run(&mut p, 120);
    let batch = p.project.batches[0].id.clone();
    let c = crate::cost::batch_cost(&p, &batch).unwrap_or_else(|| panic!("sin costo"));
    assert_eq!((c.bottles, c.cases), (10.0, 5.0));
    let per = c.per_bottle().unwrap_or(f64::NAN);
    assert!((per - c.total() / 10.0).abs() < 1e-9);
    assert!((c.per_case().unwrap_or(f64::NAN) - 2.0 * per).abs() < 1e-9);
}

#[test]
fn start_is_all_or_nothing_and_needs_e8_and_permission() {
    let mut p = plant(line());
    // 300 L piden 600 botellas y solo hay 100.
    assert!(matches!(
        start(&mut p, 300.0),
        Err(CommandError::Material(_))
    ));
    let inv = &p.project.inventory;
    assert!(
        !inv.movements()
            .iter()
            .any(|m| m.stage == Some(Stage::E8ReadyForPackaging))
    );
    let denied = p.execute(
        Command::Packaging(PackagingCommand::Start { liters: None }),
        user("operador"),
        T0,
    );
    assert!(denied.is_err());
    let back = p.execute(
        Command::ForceStage {
            stage: Stage::E7Conditioning,
        },
        user("supervisor"),
        T0,
    );
    assert!(back.is_ok(), "{back:?}");
    assert!(matches!(
        start(&mut p, 5.0),
        Err(CommandError::WrongStage(_))
    ));
}

#[test]
fn stopping_early_consumes_what_was_used_and_releases_the_rest() {
    let mut p = plant(line());
    assert!(start(&mut p, 5.0).is_ok());
    run(&mut p, 4);
    let stopped = p.execute(
        Command::Packaging(PackagingCommand::Stop),
        user("supervisor"),
        T0,
    );
    assert!(stopped.is_ok(), "{stopped:?}");
    let r = p.packaging();
    assert_eq!(r.state, LineState::Done);
    let taken = r.stations[0].taken as f64;
    assert!(taken > 0.0 && taken < 10.0);
    assert_eq!(consumed(&p, "botella"), taken);
    assert!(still_reserved(&p) < 1e-9);
}
