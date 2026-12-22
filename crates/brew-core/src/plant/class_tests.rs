//! Clases de material como datos: sus reglas al recibir, al traspasar y al apartar.

use jiff::Timestamp;
use jiff::civil::date;

use super::Plant;
use crate::materials::{
    InventoryCommand, Location, MaterialClass, MaterialKind, MaterialUnit, Warehouse,
};
use crate::production::BatchCommand;
use crate::settings::PickPolicy;
use crate::test_support::{stock, store_project, user};
use crate::{Command, CommandError, EditCommand, ElementId, LotStatus};

fn plant() -> Plant {
    let mut p = store_project();
    let mut yeast = MaterialClass::base(MaterialKind::Yeast, MaterialUnit::Piece);
    yeast.min_c = Some(2.0);
    yeast.max_c = Some(8.0);
    yeast.requires_expiry = true;
    yeast.inspection = true;
    yeast.warehouse = Some(ElementId::new("frio"));
    let mut malt = MaterialClass::base(MaterialKind::Malt, MaterialUnit::Kilogram);
    malt.policy = Some(PickPolicy::Fifo);
    malt.requires_lot = false;
    p.inventory.classes = vec![yeast, malt];
    p.settings.store.inspection_required = false;
    for m in &mut p.inventory.materials {
        m.class = match m.kind {
            MaterialKind::Yeast => Some(ElementId::new("mc-yeast")),
            MaterialKind::Malt => Some(ElementId::new("mc-malt")),
            _ => None,
        };
    }
    let place = |id: &str, min_c, max_c| Location {
        id: ElementId::new(id),
        code: id.to_uppercase(),
        min_c,
        max_c,
        ..Default::default()
    };
    p.inventory.warehouses = vec![
        Warehouse {
            id: ElementId::new("ap"),
            code: "AP".into(),
            name: "Almacén principal".into(),
            locations: vec![place("Bodega A", Some(15.0), Some(25.0))],
            ..Default::default()
        },
        Warehouse {
            id: ElementId::new("frio"),
            code: "FR".into(),
            name: "Cámara fría".into(),
            locations: vec![place("camara", Some(3.0), Some(5.0))],
            ..Default::default()
        },
    ];
    Plant::new(p, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

fn receive(
    p: &mut Plant,
    material: &str,
    lot: &str,
    expires: bool,
    at: &str,
) -> Result<ElementId, CommandError> {
    p.execute(
        Command::Inventory(InventoryCommand::Receive {
            material_id: ElementId::new(material),
            supplier_id: ElementId::new("prov-1"),
            document: "F-1".into(),
            supplier_lot: lot.into(),
            quantity: 1.0,
            expires: expires.then(|| date(2030, 1, 1)),
            location: at.into(),
            order: None,
            unit_cost: None,
        }),
        user("supervisor"),
        Timestamp::UNIX_EPOCH,
    )
    .map(|e| e.source_id.clone())
}

#[test]
fn class_rules_apply_on_receipt_and_transfer() {
    let mut p = plant();
    assert!(
        receive(&mut p, "levadura", "US-1", false, "").is_err(),
        "pide caducidad"
    );
    assert!(
        receive(&mut p, "levadura", "US-1", true, "Bodega A").is_err(),
        "15–25 °C no sirve"
    );
    let yeast = receive(&mut p, "levadura", "US-1", true, "").unwrap_or_else(|e| panic!("{e}"));
    let inv = &p.project.inventory;
    assert_eq!(
        inv.location_of(&yeast),
        Some(ElementId::new("camara")),
        "almacén de la clase"
    );
    assert_eq!(
        inv.lot(&yeast).map(|l| l.status),
        Some(LotStatus::Quarantine),
        "inspección de la clase"
    );
    let malt = receive(&mut p, "malta", "", false, "").unwrap_or_else(|e| panic!("{e}"));
    let inv = &p.project.inventory;
    assert_eq!(inv.lot(&malt).map(|l| l.supplier_lot.as_str()), Some("S/L"));
    assert_eq!(inv.lot(&malt).map(|l| l.status), Some(LotStatus::Approved));
    let moved = p.execute(
        Command::Inventory(InventoryCommand::Transfer {
            lot_id: yeast,
            to: "Bodega A".into(),
            reason: String::new(),
        }),
        user("supervisor"),
        Timestamp::UNIX_EPOCH,
    );
    assert!(moved.is_err(), "la levadura no va a 15–25 °C");
}

#[test]
fn class_policy_overrides_the_project() {
    let mut p = plant();
    assert_eq!(p.project.settings.store.policy, PickPolicy::Fefo);
    p.project.settings.store.inspection_required = true;
    let old = stock(&mut p, "malta", 5.0, Some(date(2030, 1, 1)), "MB-1");
    let soon = stock(&mut p, "malta", 5.0, Some(date(2029, 1, 1)), "MB-2");
    stock(&mut p, "lupulo", 1.0, None, "LC-1");
    let _ = receive(&mut p, "levadura", "US-1", true, "");
    p.execute(
        Command::Inventory(InventoryCommand::Inspect {
            lot_id: ElementId::new("L-0004"),
            result: crate::materials::Inspection::Approved,
            notes: String::new(),
        }),
        user("supervisor"),
        Timestamp::UNIX_EPOCH,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    p.execute(
        Command::Batch(BatchCommand::Create {
            recipe_id: ElementId::new("pale-ale"),
        }),
        user("supervisor"),
        Timestamp::UNIX_EPOCH,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let inv = &p.project.inventory;
    assert_eq!(
        (inv.reserved(&old, None), inv.reserved(&soon, None)),
        (5.0, 0.0),
        "FIFO de la clase"
    );
}

#[test]
fn classes_are_edited_with_undo_and_checked() {
    let mut p = plant();
    let run = |p: &mut Plant, c: EditCommand| {
        p.execute(Command::Edit(c), user("admin"), Timestamp::UNIX_EPOCH)
            .map(|_| ())
    };
    let remove = |id: &str| EditCommand::RemoveMaterialClass {
        class_id: ElementId::new(id),
    };
    assert!(run(&mut p, remove("mc-malt")).is_err(), "la malta la usa");
    let wrong = EditCommand::AssignMaterialClass {
        material_id: ElementId::new("lupulo"),
        class_id: Some(ElementId::new("mc-yeast")),
    };
    assert!(run(&mut p, wrong).is_err(), "kg contra piezas");
    let hops = MaterialClass::base(MaterialKind::Hops, MaterialUnit::Kilogram);
    assert_eq!(
        run(
            &mut p,
            EditCommand::SetMaterialClass {
                class: Box::new(hops)
            }
        ),
        Ok(())
    );
    let right = EditCommand::AssignMaterialClass {
        material_id: ElementId::new("lupulo"),
        class_id: Some(ElementId::new("mc-hops")),
    };
    assert_eq!(run(&mut p, right), Ok(()));
    assert!(
        p.project
            .inventory
            .class_of(&ElementId::new("lupulo"))
            .is_some()
    );
    p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        p.project
            .inventory
            .class_of(&ElementId::new("lupulo"))
            .is_none()
    );
}
