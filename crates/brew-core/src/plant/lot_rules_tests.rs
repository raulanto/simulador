//! Reglas de lote: formato del lote interno, validación del lote del proveedor, inspección
//! opcional y política de salida FIFO o FEFO aplicada al reservar.

use jiff::Timestamp;
use jiff::civil::date;

use super::Plant;
use crate::materials::InventoryCommand;
use crate::production::BatchCommand;
use crate::settings::PickPolicy;
use crate::test_support::{stock, store_project, user};
use crate::{Command, CommandError, ElementId, LotStatus};

fn receive(p: &mut Plant, supplier_lot: &str, document: &str) -> Result<ElementId, CommandError> {
    p.execute(
        Command::Inventory(InventoryCommand::Receive {
            material_id: ElementId::new("malta"),
            supplier_id: ElementId::new("prov-1"),
            document: document.into(),
            supplier_lot: supplier_lot.into(),
            quantity: 1.0,
            expires: None,
            location: "Bodega A".into(),
            order: None,
            unit_cost: None,
        }),
        user("supervisor"),
        Timestamp::UNIX_EPOCH,
    )
    .map(|e| e.source_id.clone())
}

#[test]
fn lot_code_follows_the_format_and_supplier_lots_are_checked() {
    let mut project = store_project();
    project.settings.store.lot_format = "{prefijo}{aammdd}-{material}-{n}".into();
    project.settings.store.inspection_required = false;
    let mut p = Plant::new(project, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let lot = receive(&mut p, "MB-1", "F-1").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lot.0, "L700101-MALTA-0001");
    let status = p.project.inventory.lot(&lot).map(|l| l.status);
    assert_eq!(
        status,
        Some(LotStatus::Approved),
        "sin inspección entra aprobado"
    );
    assert!(receive(&mut p, "", "F-1").is_err(), "vacío");
    assert!(
        receive(&mut p, "MB;1", "F-2").is_err(),
        "carácter no admitido"
    );
    assert!(receive(&mut p, "", "F-2").is_err(), "vacío");
}

/// Dos lotes de malta: el primero en entrar caduca después. FEFO aparta el segundo; FIFO, el
/// primero.
#[test]
fn fifo_and_fefo_pick_different_lots() {
    let reserved_from = |policy| {
        let mut project = store_project();
        project.settings.store.policy = policy;
        let mut p = Plant::new(project, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
        let old = stock(&mut p, "malta", 5.0, Some(date(2030, 1, 1)), "MB-1");
        let soon = stock(&mut p, "malta", 5.0, Some(date(2029, 1, 1)), "MB-2");
        stock(&mut p, "lupulo", 1.0, None, "LC-1");
        stock(&mut p, "levadura", 1.0, None, "US-1");
        p.execute(
            Command::Batch(BatchCommand::Create {
                recipe_id: ElementId::new("pale-ale"),
            }),
            user("supervisor"),
            Timestamp::UNIX_EPOCH,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let inv = &p.project.inventory;
        (inv.reserved(&old, None), inv.reserved(&soon, None))
    };
    assert_eq!(reserved_from(PickPolicy::Fefo), (0.0, 5.0));
    assert_eq!(reserved_from(PickPolicy::Fifo), (5.0, 0.0));
}
