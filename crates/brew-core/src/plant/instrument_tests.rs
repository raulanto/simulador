//! Instrumentos del catálogo y sensores montados: el tag sale del equipo según ISA-5.1, no se
//! quita lo que se usa y todo se deshace.

use super::*;
use crate::catalog::default_instrument;
use crate::command::EditCommand;
use crate::condition::Condition;
use crate::interlock::Interlock;
use crate::sensor::SensorKind;
use crate::test_support::project;

fn edit(p: &mut Plant, c: EditCommand) -> Result<(), CommandError> {
    p.execute(
        Command::Edit(c),
        UserId("ana".into()),
        Timestamp::UNIX_EPOCH,
    )
    .map(|_| ())
}

fn plant() -> Plant {
    Plant::new(project(), Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_sensor_is_mounted_with_an_isa_tag_and_undone() {
    let mut p = plant();
    let add = |id: &str| EditCommand::AddSensor {
        instrument_id: default_instrument(SensorKind::Level),
        equipment_id: ElementId::new(id),
    };
    assert_eq!(edit(&mut p, add("tk-102")), Ok(()));
    assert_eq!(edit(&mut p, add("tk-102")), Ok(()));
    let tags: Vec<&str> = p.project.sensors.iter().map(|s| s.tag.as_str()).collect();
    assert_eq!(tags, ["TT-101", "LT-102", "LT-102A"]);
    let lt = &p.project.sensors[1];
    assert_eq!(lt.instrument, Some(default_instrument(SensorKind::Level)));
    assert_eq!(lt.unit.ucum(), "L");
    assert!(lt.noise > 0.0);
    assert!(
        p.log()
            .all()
            .iter()
            .any(|e| e.kind.describe(&e.source_id).contains("LT-102 montado"))
    );
    assert_eq!(
        p.execute(Command::Undo, UserId("ana".into()), Timestamp::UNIX_EPOCH)
            .map(|_| ()),
        Ok(())
    );
    assert_eq!(p.project.sensors.len(), 2);
}

#[test]
fn a_used_sensor_or_instrument_is_not_removed() {
    let mut p = plant();
    p.project.interlocks.push(Interlock {
        equipment_id: ElementId::new("tk-101"),
        description: "no calentar en seco".into(),
        conditions: vec![Condition::SensorAtLeast {
            sensor_id: ElementId::new("tt-101"),
            value: 0.0,
        }],
        id: ElementId::new("il-001"),
        ..Default::default()
    });
    let removed = edit(
        &mut p,
        EditCommand::RemoveSensor {
            sensor_id: ElementId::new("tt-101"),
        },
    );
    assert!(matches!(removed, Err(CommandError::InvalidParameter(m)) if m.contains("algo lo usa")));
    p.project.interlocks.clear();
    p.project.sensors[0].instrument = Some(default_instrument(SensorKind::Temperature));
    let inst = edit(
        &mut p,
        EditCommand::RemoveInstrumentType {
            instrument_id: default_instrument(SensorKind::Temperature),
        },
    );
    assert!(matches!(inst, Err(CommandError::InvalidParameter(m)) if m.contains("TT-101")));
    assert_eq!(
        edit(
            &mut p,
            EditCommand::RemoveSensor {
                sensor_id: ElementId::new("tt-101")
            }
        ),
        Ok(())
    );
    assert!(p.project.sensors.is_empty());
}

#[test]
fn tags_and_instrument_changes_follow_isa_5_1() {
    let mut p = plant();
    p.project.sensors[0].instrument = Some(default_instrument(SensorKind::Temperature));
    let mut s = p.project.sensors[0].clone();
    s.tag = "PT-101".into();
    let bad = edit(
        &mut p,
        EditCommand::SetSensor {
            sensor: Box::new(s.clone()),
        },
    );
    assert!(matches!(bad, Err(CommandError::InvalidParameter(m)) if m.contains("ISA-5.1")));
    s.tag = "TT-110".into();
    assert_eq!(
        edit(
            &mut p,
            EditCommand::SetSensor {
                sensor: Box::new(s)
            }
        ),
        Ok(())
    );
    // Con un sensor montado, el tipo no cambia de función: cambiaría el sentido del tag.
    let mut ty = p.project.instruments[0].clone();
    ty.function = "I".into();
    assert!(
        edit(
            &mut p,
            EditCommand::SetInstrumentType {
                instrument: Box::new(ty.clone())
            }
        )
        .is_err()
    );
    ty.principle = "Pt1000".into();
    ty.function = "T".into();
    assert_eq!(
        edit(
            &mut p,
            EditCommand::SetInstrumentType {
                instrument: Box::new(ty)
            }
        ),
        Ok(())
    );
    assert_eq!(p.project.instruments[0].principle, "Pt1000");
}
