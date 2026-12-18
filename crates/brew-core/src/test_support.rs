//! Fixtures compartidas por las pruebas del dominio.

use crate::connection::{Connection, Port, PortDirection, PortKind, PortRef};
use crate::equipment::{Equipment, EquipmentKind, EquipmentState};
use crate::event::Severity;
use crate::id::ElementId;
use crate::project::Project;
use crate::sensor::{Comparison, Sensor, SensorKind, Threshold};
use crate::units::{PositionMm, Range, SizeMm, Unit};

pub fn port(id: &str, kind: PortKind, direction: PortDirection) -> Port {
    Port {
        id: id.into(),
        kind,
        direction,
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
    }
}

pub fn sensor(id: &str, on: &str) -> Sensor {
    let above = |severity, value| Threshold {
        severity,
        comparison: Comparison::Above,
        value,
    };
    Sensor {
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
        thresholds: vec![
            above(Severity::Warning, 80.0),
            above(Severity::Critical, 100.0),
        ],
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
    });
    p
}
