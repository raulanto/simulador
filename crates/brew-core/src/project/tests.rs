//! Pruebas de validación del proyecto.

use super::*;
use crate::error::ProjectError;
use crate::test_support::{project, sensor};
use crate::units::{Range, Unit};

#[test]
fn valid_project_passes() {
    assert_eq!(project().validate(), Ok(()));
}

#[test]
fn duplicate_id_and_tag_are_rejected() {
    let mut p = project();
    p.sensors.push(sensor("tk-101", "tk-101"));
    assert!(matches!(p.validate(), Err(ProjectError::DuplicateId(_))));

    let mut p = project();
    let mut s = sensor("tt-102", "tk-101");
    s.tag = "TT-101".into();
    p.sensors.push(s);
    assert!(matches!(p.validate(), Err(ProjectError::DuplicateTag(_))));
}

#[test]
fn sensor_must_be_mounted_on_existing_equipment() {
    let mut p = project();
    p.sensors[0].equipment_id = ElementId::new("fantasma");
    assert!(matches!(
        p.validate(),
        Err(ProjectError::UnknownEquipment { .. })
    ));
}

#[test]
fn sensor_unit_must_match_kind() {
    let mut p = project();
    p.sensors[0].unit = Unit::Pascal;
    assert!(matches!(p.validate(), Err(ProjectError::WrongUnit { .. })));
}

#[test]
fn sensor_with_inverted_range_is_invalid() {
    let mut p = project();
    p.sensors[0].range = Range {
        min: 10.0,
        max: 5.0,
    };
    assert!(matches!(p.validate(), Err(ProjectError::InvalidSensor(_))));
}

#[test]
fn connection_needs_existing_ports_of_compatible_kind() {
    let mut p = project();
    p.connections[0].to.port_id = "nada".into();
    assert!(matches!(
        p.validate(),
        Err(ProjectError::UnknownPort { .. })
    ));

    let mut p = project();
    let c = &mut p.connections[0];
    std::mem::swap(&mut c.from, &mut c.to);
    assert!(matches!(
        p.validate(),
        Err(ProjectError::IncompatiblePorts(_))
    ));
}

#[test]
fn future_schema_is_rejected() {
    let mut p = project();
    p.schema = SCHEMA_VERSION + 1;
    assert!(matches!(p.validate(), Err(ProjectError::Schema { .. })));
}

#[test]
fn project_serializes_and_back() {
    let p = project();
    let json = serde_json::to_string(&p).unwrap_or_default();
    let back: Result<Project, _> = serde_json::from_str(&json);
    assert_eq!(back.ok(), Some(p));
}

#[test]
fn interlock_on_unknown_sensor_is_rejected() {
    use crate::condition::Condition;
    use crate::interlock::Interlock;
    let mut p = project();
    p.interlocks.push(Interlock {
        equipment_id: ElementId::new("tk-101"),
        description: "nivel mínimo".into(),
        conditions: vec![Condition::SensorAtLeast {
            sensor_id: ElementId::new("lt-999"),
            value: 20.0,
        }],
        id: ElementId::new("il-001"),
        ..Default::default()
    });
    assert!(matches!(
        p.validate(),
        Err(ProjectError::UnknownReference { .. })
    ));
}
