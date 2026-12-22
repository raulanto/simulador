//! KPIs a partir de eventos armados a mano.

use jiff::Timestamp;

use super::*;
use crate::equipment::EquipmentState::{Off, On};
use crate::event::Severity;
use crate::test_support::project;

fn event(seq: u64, source: &str, t: f64, kind: EventKind) -> Event {
    Event {
        seq,
        source_id: ElementId::new(source),
        user_id: None,
        sim_time_s: t,
        wall_time: Timestamp::UNIX_EPOCH,
        severity: Severity::Info,
        kind,
    }
}

#[test]
fn stage_time_energy_alerts_and_availability() {
    let mut p = project();
    if let Some(e) = p.equipment_mut(&ElementId::new("tk-101")) {
        e.power_w = Some(3600.0);
    }
    let stage = |from, to| EventKind::StageChanged {
        text: String::new(),
        from,
        to,
        forced: false,
    };
    let events = [
        event(
            0,
            "tk-101",
            100.0,
            EventKind::EquipmentStateChanged { from: Off, to: On },
        ),
        event(
            1,
            "planta",
            400.0,
            stage(Stage::E0Preparation, Stage::E1WaterHeating),
        ),
        event(
            2,
            "tk-101",
            1100.0,
            EventKind::EquipmentStateChanged { from: On, to: Off },
        ),
        event(
            3,
            "tt-101",
            1200.0,
            EventKind::AlertRaised {
                alert_id: ElementId::new("a-1"),
                severity: Severity::Warning,
                value: 80.0,
                threshold: 78.0,
                source: "H".into(),
            },
        ),
        event(4, "tk-102", 500.0, EventKind::FaultInjected),
        event(5, "tk-102", 700.0, EventKind::FaultReset),
    ];
    let inv = Inventory::default();
    let k = compute(&KpiInput {
        project: &p,
        inventory: &inv,
        recipe: None,
        batch_id: &ElementId::new("b"),
        events: &events,
        start_s: 0.0,
        end_s: 2000.0,
        liters: Some(18.0),
        og_density: None,
    });
    assert_eq!(
        k.stage_times,
        [
            StageTime {
                stage: Stage::E0Preparation,
                seconds: 400.0
            },
            StageTime {
                stage: Stage::E1WaterHeating,
                seconds: 1600.0
            },
        ]
    );
    // 3600 W durante 1000 s = 1 kWh.
    assert!((k.energy_kwh - 1.0).abs() < 1e-9);
    assert_eq!(k.alerts, 1);
    let tk102 = k
        .availability
        .iter()
        .find(|a| a.equipment_id.0 == "tk-102")
        .map(|a| a.ratio);
    assert_eq!(tk102, Some(0.9));
    assert_eq!(k.yield_pct, None, "sin receta no hay litros esperados");
}

#[test]
fn yield_and_mash_efficiency_use_what_was_consumed() {
    use crate::materials::{Lot, LotStatus, Material, MaterialUnit, Movement};
    use crate::production::RecipeLine;
    let mut inv = Inventory::default();
    inv.materials.push(Material {
        id: ElementId::new("malta"),
        code: "MAL".into(),
        name: "Malta".into(),
        kind: MaterialKind::Malt,
        unit: MaterialUnit::Kilogram,
        reorder_point: 0.0,
        supplier_id: None,
        class: None,
    });
    inv.lots.push(Lot {
        id: ElementId::new("L-0001"),
        material_id: ElementId::new("malta"),
        supplier_id: ElementId::new("prov"),
        supplier_lot: "X".into(),
        document: "F".into(),
        order: None,
        expires: None,
        location: "A".into(),
        status: LotStatus::Approved,
        notes: String::new(),
        received_by: crate::event::UserId("ana".into()),
        received_at: Timestamp::UNIX_EPOCH,
        unit_cost: None,
        batch_id: None,
    });
    inv.record(Movement {
        seq: 0,
        kind: MovementKind::Consumption,
        lot_id: ElementId::new("L-0001"),
        quantity: 5.0,
        batch_id: Some(ElementId::new("b")),
        stage: Some(Stage::E2Mashing),
        reason: String::new(),
        to: None,
        user: crate::event::UserId("ana".into()),
        wall_time: Timestamp::UNIX_EPOCH,
        sim_time_s: 0.0,
    });
    let recipe = Recipe {
        id: ElementId::new("r"),
        name: "r".into(),
        volume_l: 20.0,
        lines: vec![RecipeLine {
            material_id: ElementId::new("malta"),
            quantity: 5.0,
            stage: Stage::E2Mashing,
            into: None,
        }],
    };
    let p = project();
    let k = compute(&KpiInput {
        project: &p,
        inventory: &inv,
        recipe: Some(&recipe),
        batch_id: &ElementId::new("b"),
        events: &[],
        start_s: 0.0,
        end_s: 10.0,
        liters: Some(18.0),
        og_density: Some(1050.0),
    });
    assert_eq!(k.yield_pct, Some(90.0));
    // 50 puntos × 18 L / (5 kg × 309) ≈ 58,3 %.
    assert!(
        k.mash_efficiency_pct
            .is_some_and(|e| (e - 58.25).abs() < 0.01),
        "{k:?}"
    );
    assert_eq!(k.materials[0].used, 5.0);
}
