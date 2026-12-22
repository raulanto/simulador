//! Varios almacenes: recepción por código, capacidad, traspasos, cuarentena y bajas protegidas.

use jiff::Timestamp;

use super::Plant;
use crate::materials::{Inspection, InventoryCommand, Location, Warehouse, WarehouseKind};
use crate::test_support::{stock, store_project, user};
use crate::{Command, CommandError, EditCommand, ElementId};

fn loc(id: &str, code: &str, capacity: Option<f64>) -> Location {
    Location {
        id: ElementId::new(id),
        code: code.into(),
        name: id.into(),
        capacity,
        ..Default::default()
    }
}

fn plant() -> Plant {
    let mut p = store_project();
    p.inventory.warehouses = vec![
        Warehouse {
            id: ElementId::new("ap"),
            code: "AP".into(),
            name: "Almacén principal".into(),
            kind: WarehouseKind::RawMaterial,
            locations: vec![
                loc("Bodega A", "A-01", None),
                loc("chico", "A-02", Some(3.0)),
            ],
        },
        Warehouse {
            id: ElementId::new("cu"),
            code: "CU".into(),
            name: "Cuarentena".into(),
            kind: WarehouseKind::Quarantine,
            locations: vec![loc("jaula", "CU-01", None)],
        },
    ];
    Plant::new(p, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

fn run(p: &mut Plant, c: Command) -> Result<(), CommandError> {
    p.execute(c, user("supervisor"), Timestamp::UNIX_EPOCH)
        .map(|_| ())
}

fn transfer(p: &mut Plant, lot: &ElementId, to: &str) -> Result<(), CommandError> {
    run(
        p,
        Command::Inventory(InventoryCommand::Transfer {
            lot_id: lot.clone(),
            to: to.into(),
            reason: String::new(),
        }),
    )
}

#[test]
fn transfers_follow_capacity_and_quarantine() {
    let mut p = plant();
    let lot = stock(&mut p, "malta", 5.0, None, "MB-1");
    let inv = |p: &Plant| p.project.inventory.clone();
    assert_eq!(inv(&p).location_of(&lot), Some(ElementId::new("Bodega A")));
    assert!(
        transfer(&mut p, &lot, "A-02").is_err(),
        "5 kg no caben en 3"
    );
    assert!(transfer(&mut p, &lot, "Z-99").is_err());
    assert_eq!(transfer(&mut p, &lot, "cu-01"), Ok(()));
    assert_eq!(inv(&p).available(&lot), 0.0, "en cuarentena no se aparta");
    assert_eq!(
        inv(&p).on_hand(&lot),
        5.0,
        "el traspaso no cambia la existencia"
    );
    assert_eq!(
        inv(&p).stock_at(&ElementId::new("jaula")),
        vec![(lot.clone(), 5.0)]
    );
    assert_eq!(transfer(&mut p, &lot, "A-01"), Ok(()));
    assert_eq!(
        inv(&p).available(&lot),
        5.0,
        "liberado al salir de cuarentena"
    );
}

#[test]
fn rejected_lot_goes_to_quarantine_and_cannot_leave() {
    let mut p = plant();
    run(
        &mut p,
        Command::Inventory(InventoryCommand::Receive {
            material_id: ElementId::new("malta"),
            supplier_id: ElementId::new("prov-1"),
            document: "F-1".into(),
            supplier_lot: "MB-9".into(),
            quantity: 1.0,
            expires: None,
            location: String::new(),
            order: None,
            unit_cost: None,
        }),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let lot = ElementId::new("L-0001");
    let inv = &p.project.inventory;
    assert_eq!(
        inv.location_of(&lot),
        Some(ElementId::new("Bodega A")),
        "la de recepción"
    );
    run(
        &mut p,
        Command::Inventory(InventoryCommand::Inspect {
            lot_id: lot.clone(),
            result: Inspection::Rejected,
            notes: String::new(),
        }),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let inv = &p.project.inventory;
    assert_eq!(inv.location_of(&lot), Some(ElementId::new("jaula")));
    assert!(transfer(&mut p, &lot, "A-01").is_err());
}

#[test]
fn used_locations_cannot_be_removed_and_edits_undo() {
    let mut p = plant();
    stock(&mut p, "malta", 1.0, None, "MB-1");
    let mut w = p.project.inventory.warehouses[0].clone();
    w.locations.remove(0);
    let set = |w: Warehouse| {
        Command::Edit(EditCommand::SetWarehouse {
            warehouse: Box::new(w),
        })
    };
    assert!(
        run(&mut p, set(w.clone())).is_err(),
        "Bodega A tiene un lote"
    );
    let remove = |id: &str| {
        Command::Edit(EditCommand::RemoveWarehouse {
            warehouse_id: ElementId::new(id),
        })
    };
    assert!(run(&mut p, remove("ap")).is_err());
    assert_eq!(run(&mut p, remove("cu")), Ok(()));
    assert_eq!(p.project.inventory.warehouses.len(), 1);
    p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(p.project.inventory.warehouses.len(), 2);
    let mut dup = p.project.inventory.warehouses[1].clone();
    dup.locations[0].code = "A-01".into();
    assert!(run(&mut p, set(dup)).is_err(), "código repetido");
}
