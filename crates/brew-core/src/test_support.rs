//! Fixtures compartidas por las pruebas del dominio.

use crate::connection::{Connection, Port, PortDirection, PortKind, PortRef};
use crate::equipment::{Equipment, EquipmentKind, EquipmentState};
use crate::id::ElementId;
use crate::project::Project;
use crate::sensor::{Alarm, AlarmMode, Limit, Priority, Sensor, SensorKind};
use crate::units::{PositionMm, Range, SizeMm, Unit};

pub fn port(id: &str, kind: PortKind, direction: PortDirection) -> Port {
    Port {
        id: id.into(),
        kind,
        direction,
        dn: None,
    }
}

pub fn equipment(
    id: &str,
    kind: EquipmentKind,
    state: EquipmentState,
    ports: Vec<Port>,
) -> Equipment {
    Equipment {
        id: ElementId::new(id),
        tag: id.to_uppercase(),
        kind,
        component: None,
        position: PositionMm { x: 0.0, y: 0.0 },
        size: SizeMm {
            width: 400.0,
            height: 500.0,
        },
        state,
        power_w: None,
        ports,
        mounted_on: None,
        style: Default::default(),
        constraints: None,
        requires_authorization: false,
    }
}

pub fn sensor(id: &str, on: &str) -> Sensor {
    let above = |limit, priority, value| Alarm {
        limit,
        value,
        priority,
        deadband: 1.2,
        on_delay_s: 3.0,
        off_delay_s: 0.0,
        mode: AlarmMode::InService,
        ..Default::default()
    };
    Sensor {
        instrument: None,
        id: ElementId::new(id),
        tag: id.to_uppercase(),
        kind: SensorKind::Temperature,
        unit: Unit::Celsius,
        equipment_id: ElementId::new(on),
        range: Range {
            min: 0.0,
            max: 120.0,
        },
        resolution: 0.1,
        offset: -0.5,
        gain: 1.01,
        period_s: 1.0,
        noise: 0.05,
        alarms: vec![
            above(Limit::High, Priority::Medium, 80.0),
            above(Limit::HighHigh, Priority::High, 100.0),
        ],
        display: None,
        fault: None,
        location: Default::default(),
        pipe: None,
        calibration: None,
        sim: Default::default(),
    }
}

/// Dos ollas unidas por una tubería y un sensor de temperatura.
pub fn project() -> Project {
    let tank = |id, ports| equipment(id, EquipmentKind::Tank, EquipmentState::Off, ports);
    let mut p = Project::new("prueba");
    p.equipment.push(tank(
        "tk-101",
        vec![port("out", PortKind::Fluid, PortDirection::Out)],
    ));
    p.equipment.push(tank(
        "tk-102",
        vec![port("in", PortKind::Fluid, PortDirection::In)],
    ));
    p.sensors.push(sensor("tt-101", "tk-101"));
    let end = |e: &str, p: &str| PortRef {
        element_id: ElementId::new(e),
        port_id: p.into(),
    };
    p.connections.push(Connection {
        id: ElementId::new("l-1"),
        from: end("tk-101", "out"),
        to: end("tk-102", "in"),
        style: Default::default(),
        spec: Some(crate::piping::PipeSpec {
            number: 1,
            ..Default::default()
        }),
        fault: None,
    });
    p
}

/// La planta de `project()` con roles base, un proveedor, tres materiales y una receta de
/// 20 L: 5 kg de malta en E2 (en TK-101), 0,06 kg de lúpulo en E4 y 1 sobre de levadura en E5.
pub fn store_project() -> Project {
    use crate::auth::{default_roles, default_users};
    use crate::materials::{Material, MaterialKind, MaterialUnit, Supplier};
    use crate::production::{Recipe, RecipeLine};
    use crate::stage::Stage;
    let mut p = project();
    p.roles = default_roles();
    p.users = default_users();
    p.inventory.suppliers.push(Supplier {
        id: ElementId::new("prov-1"),
        name: "Maltería del Norte".into(),
    });
    let material = |id: &str, name: &str, kind, unit, reorder_point| Material {
        id: ElementId::new(id),
        code: id.to_uppercase(),
        name: name.into(),
        kind,
        unit,
        reorder_point,
        supplier_id: Some(ElementId::new("prov-1")),
        class: None,
    };
    p.inventory.materials = vec![
        material(
            "malta",
            "Malta pale",
            MaterialKind::Malt,
            MaterialUnit::Kilogram,
            2.0,
        ),
        material(
            "lupulo",
            "Lúpulo Cascade",
            MaterialKind::Hops,
            MaterialUnit::Kilogram,
            0.05,
        ),
        material(
            "levadura",
            "Levadura US-05",
            MaterialKind::Yeast,
            MaterialUnit::Piece,
            1.0,
        ),
    ];
    let line = |m: &str, quantity, stage, into: Option<&str>| RecipeLine {
        material_id: ElementId::new(m),
        quantity,
        stage,
        into: into.map(ElementId::new),
    };
    p.recipes.push(Recipe {
        id: ElementId::new("pale-ale"),
        name: "Pale ale 20 L".into(),
        volume_l: 20.0,
        lines: vec![
            line("malta", 5.0, Stage::E2Mashing, Some("tk-101")),
            line("lupulo", 0.06, Stage::E4Boil, None),
            line("levadura", 1.0, Stage::E5CoolingPitching, None),
        ],
    });
    p
}

pub fn user(id: &str) -> crate::event::UserId {
    crate::event::UserId(id.into())
}

/// Recibe y aprueba un lote como supervisor; devuelve su lote interno.
pub fn stock(
    plant: &mut crate::plant::Plant,
    material: &str,
    quantity: f64,
    expires: Option<jiff::civil::Date>,
    supplier_lot: &str,
) -> ElementId {
    use crate::command::Command;
    use crate::materials::{Inspection, InventoryCommand};
    let at = jiff::Timestamp::UNIX_EPOCH;
    let received = plant.execute(
        Command::Inventory(InventoryCommand::Receive {
            material_id: ElementId::new(material),
            supplier_id: ElementId::new("prov-1"),
            document: "F-100".into(),
            supplier_lot: supplier_lot.into(),
            quantity,
            expires,
            location: "Bodega A".into(),
            order: None,
            unit_cost: None,
        }),
        user("operador"),
        at,
    );
    let lot = received
        .map(|e| e.source_id.clone())
        .unwrap_or_else(|e| panic!("{e}"));
    let inspected = plant.execute(
        Command::Inventory(InventoryCommand::Inspect {
            lot_id: lot.clone(),
            result: Inspection::Approved,
            notes: String::new(),
        }),
        user("supervisor"),
        at,
    );
    assert!(inspected.is_ok(), "{inspected:?}");
    lot
}
