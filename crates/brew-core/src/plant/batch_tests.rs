//! Almacén y lotes de producción: recepción, inspección, ajustes, reservas FEFO, consumo por
//! etapa, trazabilidad, cierre con KPIs y cancelación.

use jiff::Timestamp;
use jiff::civil::date;

use super::Plant;
use crate::command::{Command, CommandError};
use crate::id::ElementId;
use crate::materials::{Inspection, InventoryCommand, LotStatus, MaterialError, MovementKind};
use crate::production::{BatchCommand, BatchStatus};
use crate::stage::Stage;
use crate::test_support::{stock, store_project, user};

fn plant() -> Plant {
    Plant::new(store_project(), Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

fn run(p: &mut Plant, c: Command, who: &str) -> Result<ElementId, CommandError> {
    p.execute(c, user(who), Timestamp::UNIX_EPOCH)
        .map(|e| e.source_id.clone())
}

fn create(p: &mut Plant) -> Result<ElementId, CommandError> {
    run(
        p,
        Command::Batch(BatchCommand::Create {
            recipe_id: ElementId::new("pale-ale"),
        }),
        "supervisor",
    )
}

fn force(p: &mut Plant, stage: Stage) {
    assert!(run(p, Command::ForceStage { stage }, "supervisor").is_ok());
}

fn full_stock(p: &mut Plant) {
    stock(p, "malta", 3.0, Some(date(2027, 6, 1)), "MAL-B");
    stock(p, "malta", 4.0, Some(date(2027, 1, 1)), "MAL-A");
    stock(p, "lupulo", 0.1, None, "LUP-1");
    stock(p, "levadura", 2.0, Some(date(2027, 3, 1)), "LEV-1");
}

#[test]
fn received_lot_waits_in_quarantine_until_inspected() {
    let mut p = plant();
    let receive = Command::Inventory(InventoryCommand::Receive {
        material_id: ElementId::new("malta"),
        supplier_id: ElementId::new("prov-1"),
        document: "F-1".into(),
        supplier_lot: "X".into(),
        quantity: 10.0,
        expires: None,
        location: "A".into(),
        order: Some("OC-7".into()),
        unit_cost: None,
    });
    let lot = run(&mut p, receive, "operador").unwrap_or_else(|e| panic!("{e}"));
    let inv = &p.project.inventory;
    assert_eq!(inv.lot(&lot).map(|l| l.status), Some(LotStatus::Quarantine));
    assert_eq!((inv.on_hand(&lot), inv.available(&lot)), (10.0, 0.0));
    let inspect = |result| {
        Command::Inventory(InventoryCommand::Inspect {
            lot_id: lot.clone(),
            result,
            notes: "humedad ok".into(),
        })
    };
    assert!(matches!(
        run(&mut p, inspect(Inspection::Approved), "operador"),
        Err(CommandError::Denied { .. })
    ));
    assert!(run(&mut p, inspect(Inspection::Approved), "supervisor").is_ok());
    assert_eq!(p.project.inventory.available(&lot), 10.0);
    assert_eq!(
        run(&mut p, inspect(Inspection::Rejected), "supervisor"),
        Err(MaterialError::AlreadyInspected(lot.clone()).into())
    );
}

#[test]
fn adjustments_need_a_reason_and_never_go_below_reserved() {
    let mut p = plant();
    full_stock(&mut p);
    assert!(create(&mut p).is_ok());
    let lot = ElementId::new("L-0002"); // MAL-A: caduca antes, se reservó entero (4 kg)
    let adjust = |delta, reason: &str| {
        Command::Inventory(InventoryCommand::Adjust {
            lot_id: lot.clone(),
            delta,
            reason: reason.into(),
        })
    };
    assert_eq!(
        run(&mut p, adjust(-1.0, " "), "supervisor"),
        Err(MaterialError::MissingReason.into())
    );
    assert!(matches!(
        run(&mut p, adjust(-1.0, "merma"), "supervisor"),
        Err(CommandError::Material(
            MaterialError::WouldGoNegative { .. }
        ))
    ));
    assert!(run(&mut p, adjust(0.5, "conteo"), "supervisor").is_ok());
    let ret = Command::Inventory(InventoryCommand::Return {
        lot_id: lot.clone(),
        quantity: 0.5,
        reason: "saco roto".into(),
    });
    assert!(run(&mut p, ret, "supervisor").is_ok());
    assert_eq!(p.project.inventory.on_hand(&lot), 4.0);
    let kinds: Vec<_> = p
        .project
        .inventory
        .movements()
        .iter()
        .map(|m| m.kind)
        .collect();
    assert!(kinds.ends_with(&[MovementKind::Adjustment, MovementKind::Return]));
}

#[test]
fn batch_reserves_fefo_or_nothing() {
    let mut p = plant();
    stock(&mut p, "malta", 3.0, None, "MAL-B");
    assert!(matches!(
        create(&mut p),
        Err(CommandError::Material(MaterialError::Shortage { .. }))
    ));
    assert!(p.project.batches.is_empty());
    assert!(
        p.project
            .inventory
            .movements()
            .iter()
            .all(|m| m.kind != MovementKind::Reservation)
    );
    full_stock(&mut p);
    let batch = create(&mut p).unwrap_or_else(|e| panic!("{e}"));
    let malt = p
        .project
        .inventory
        .reserved_for(&batch, &ElementId::new("malta"));
    let by_lot: Vec<(String, f64)> = malt
        .iter()
        .map(|m| (m.lot_id.0.clone(), m.quantity))
        .collect();
    // L-0003 (MAL-A, enero) primero, después L-0002 (MAL-B, junio); L-0001 no caduca: al final.
    assert_eq!(
        by_lot,
        [("L-0003".to_string(), 4.0), ("L-0002".to_string(), 1.0)]
    );
    assert!(matches!(create(&mut p), Err(CommandError::BatchOpen(_))));
}

#[test]
fn without_a_batch_the_plant_cannot_leave_preparation() {
    let p = plant();
    assert!(
        p.materials_blocker(Stage::E1WaterHeating)
            .is_some_and(|r| r.contains("lote"))
    );
}

#[test]
fn full_batch_consumes_by_stage_and_traces_both_ways() {
    let mut p = plant();
    full_stock(&mut p);
    let batch = create(&mut p).unwrap_or_else(|e| panic!("{e}"));
    for stage in [
        Stage::E1WaterHeating,
        Stage::E2Mashing,
        Stage::E3Lautering,
        Stage::E4Boil,
    ] {
        force(&mut p, stage);
    }
    let used = |p: &Plant| {
        p.project
            .inventory
            .movements()
            .iter()
            .filter(|m| m.kind == MovementKind::Consumption)
            .count()
    };
    assert_eq!(used(&p), 3, "malta de dos lotes y el lúpulo");
    for stage in [
        Stage::E5CoolingPitching,
        Stage::E6Fermentation,
        Stage::E7Conditioning,
        Stage::E8ReadyForPackaging,
    ] {
        force(&mut p, stage);
    }
    let close = Command::Batch(BatchCommand::Close {
        batch_id: batch.clone(),
    });
    assert_eq!(
        run(&mut p, close.clone(), "supervisor"),
        Err(CommandError::WrongStage(
            "cerrar un lote en la última etapa (E9 · Cierre del lote en la cervecería)"
        ))
    );
    force(&mut p, Stage::E9BatchClosure);
    assert!(run(&mut p, close, "supervisor").is_ok());

    let back = p.project.inventory.trace_back(&batch);
    let mut lots: Vec<&str> = back.iter().map(|t| t.supplier_lot.as_str()).collect();
    lots.sort();
    assert_eq!(lots, ["LEV-1", "LUP-1", "MAL-A", "MAL-B"]);
    let forward = p.project.inventory.trace_forward("MAL-A");
    assert_eq!(
        forward
            .iter()
            .map(|t| (&t.batch_id, t.quantity))
            .collect::<Vec<_>>(),
        [(&batch, 4.0)]
    );

    let b = p.project.batch(&batch);
    assert_eq!(b.map(|b| b.status), Some(BatchStatus::Closed));
    let kpis = b.and_then(|b| b.kpis.clone()).unwrap_or_default();
    assert!(
        kpis.materials
            .iter()
            .all(|m| (m.used - m.planned).abs() < 1e-9),
        "{kpis:?}"
    );
    // Al cerrar se libera lo que sobró: 0,04 kg de lúpulo y un sobre de levadura no estaban reservados.
    assert_eq!(
        p.project
            .inventory
            .reserved(&ElementId::new("L-0004"), None),
        0.0
    );
}

#[test]
fn cancelling_releases_what_was_reserved() {
    let mut p = plant();
    full_stock(&mut p);
    let batch = create(&mut p).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        run(
            &mut p,
            Command::Batch(BatchCommand::Cancel {
                batch_id: batch.clone()
            }),
            "supervisor"
        )
        .is_ok()
    );
    assert_eq!(
        p.project.inventory.available_of(&ElementId::new("malta")),
        7.0
    );
    assert!(create(&mut p).is_ok(), "cancelado, se puede abrir otro");
}
