//! Existencias, FEFO, trazabilidad y avisos, directo sobre el inventario.

use jiff::Timestamp;
use jiff::civil::{Date, date};

use super::*;
use crate::event::UserId;

fn lot(
    inv: &mut Inventory,
    material: &str,
    quantity: f64,
    expires: Option<Date>,
    status: LotStatus,
) -> ElementId {
    let id = inv.next_lot_id();
    inv.lots.push(Lot {
        id: id.clone(),
        material_id: ElementId::new(material),
        supplier_id: ElementId::new("prov"),
        supplier_lot: format!("P-{}", id.0),
        document: "F".into(),
        order: None,
        expires,
        location: "A".into(),
        status,
        notes: String::new(),
        received_by: UserId("ana".into()),
        received_at: Timestamp::UNIX_EPOCH,
        unit_cost: None,
        batch_id: None,
    });
    move_(inv, MovementKind::Receipt, &id, quantity, None);
    id
}

fn move_(
    inv: &mut Inventory,
    kind: MovementKind,
    lot: &ElementId,
    quantity: f64,
    batch: Option<&str>,
) {
    let seq = inv.movements().len() as u64;
    inv.record(Movement {
        seq,
        kind,
        lot_id: lot.clone(),
        quantity,
        batch_id: batch.map(ElementId::new),
        stage: None,
        reason: String::new(),
        to: None,
        user: UserId("ana".into()),
        wall_time: Timestamp::UNIX_EPOCH,
        sim_time_s: 0.0,
    });
}

fn inventory() -> Inventory {
    let mut inv = Inventory::default();
    inv.materials.push(Material {
        id: ElementId::new("malta"),
        code: "MAL".into(),
        name: "Malta".into(),
        kind: MaterialKind::Malt,
        unit: MaterialUnit::Kilogram,
        reorder_point: 5.0,
        supplier_id: None,
        class: None,
    });
    inv
}

const TODAY: Date = date(2027, 1, 1);

#[test]
fn stock_comes_from_the_movements() {
    let mut inv = inventory();
    let a = lot(&mut inv, "malta", 10.0, None, LotStatus::Approved);
    move_(&mut inv, MovementKind::Reservation, &a, 6.0, Some("b1"));
    move_(&mut inv, MovementKind::Consumption, &a, 4.0, Some("b1"));
    move_(&mut inv, MovementKind::Adjustment, &a, -0.5, None);
    assert_eq!(inv.on_hand(&a), 5.5);
    assert_eq!(inv.reserved(&a, None), 2.0);
    assert_eq!(inv.available(&a), 3.5);
}

#[test]
fn fefo_takes_what_expires_first_and_skips_expired_or_unapproved() {
    let mut inv = inventory();
    let never = lot(&mut inv, "malta", 5.0, None, LotStatus::Approved);
    let late = lot(
        &mut inv,
        "malta",
        5.0,
        Some(date(2027, 9, 1)),
        LotStatus::Approved,
    );
    let soon = lot(
        &mut inv,
        "malta",
        2.0,
        Some(date(2027, 2, 1)),
        LotStatus::Approved,
    );
    lot(
        &mut inv,
        "malta",
        9.0,
        Some(date(2026, 12, 1)),
        LotStatus::Approved,
    ); // caducado
    lot(
        &mut inv,
        "malta",
        9.0,
        Some(date(2027, 1, 15)),
        LotStatus::Quarantine,
    );
    let picks = inv
        .fefo(&ElementId::new("malta"), 8.0, TODAY)
        .unwrap_or_default();
    let got: Vec<(ElementId, f64)> = picks.into_iter().map(|p| (p.lot_id, p.quantity)).collect();
    assert_eq!(got, [(soon, 2.0), (late, 5.0), (never, 1.0)]);
    assert!(matches!(
        inv.fefo(&ElementId::new("malta"), 13.0, TODAY),
        Err(MaterialError::Shortage { available, .. }) if available == 12.0
    ));
}

#[test]
fn traceability_goes_both_ways() {
    let mut inv = inventory();
    let a = lot(&mut inv, "malta", 10.0, None, LotStatus::Approved);
    let b = lot(&mut inv, "malta", 10.0, None, LotStatus::Approved);
    for (l, batch, q) in [(&a, "b1", 3.0), (&b, "b1", 2.0), (&a, "b2", 4.0)] {
        move_(&mut inv, MovementKind::Reservation, l, q, Some(batch));
        move_(&mut inv, MovementKind::Consumption, l, q, Some(batch));
    }
    let back: Vec<(String, f64)> = inv
        .trace_back(&ElementId::new("b1"))
        .into_iter()
        .map(|t| (t.supplier_lot, t.quantity))
        .collect();
    assert_eq!(
        back,
        [("P-L-0001".to_string(), 3.0), ("P-L-0002".to_string(), 2.0)]
    );
    let forward: Vec<String> = inv
        .trace_forward("P-L-0001")
        .into_iter()
        .map(|t| t.batch_id.0)
        .collect();
    assert_eq!(forward, ["b1", "b2"]);
}

#[test]
fn warnings_cover_reorder_expiry_and_quarantine() {
    let mut inv = inventory();
    lot(
        &mut inv,
        "malta",
        1.0,
        Some(date(2027, 1, 20)),
        LotStatus::Approved,
    );
    lot(
        &mut inv,
        "malta",
        1.0,
        Some(date(2026, 12, 31)),
        LotStatus::Approved,
    );
    lot(&mut inv, "malta", 1.0, None, LotStatus::Quarantine);
    let kinds: Vec<WarningKind> = inv.warnings(TODAY).into_iter().map(|w| w.kind).collect();
    assert!(matches!(kinds[0], WarningKind::BelowReorder { .. }));
    assert_eq!(
        &kinds[1..],
        [
            WarningKind::ExpiresSoon { days: 19 },
            WarningKind::Expired,
            WarningKind::InQuarantine
        ]
    );
}
