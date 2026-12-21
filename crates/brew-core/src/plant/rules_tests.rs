//! Alarmas editables, interbloqueos (retardo, Y/O, enclavamiento, bypass), sensores en
//! tubería y calibración.

use super::run_tests::{at_least, id, kinds, plant_with, run, state, tick};
use super::*;
use crate::command::EditCommand;
use crate::condition::Condition;
use crate::event::SafetyEvent;
use crate::interlock::{Combine, Interlock, InterlockCommand, InterlockStatus};
use crate::sensor::{Alarm, Limit, Priority};

fn alarm(limit: Limit, value: f64) -> Alarm {
    Alarm {
        limit,
        value,
        priority: Priority::High,
        ..Default::default()
    }
}

fn set_alarms(alarms: Vec<Alarm>) -> Command {
    Command::Edit(EditCommand::SetAlarms {
        sensor_id: id("tt-101"),
        alarms,
    })
}

#[test]
fn alarms_are_validated_saved_with_event_and_undone() {
    let mut p = plant_with(vec![], vec![]);
    let before = p.project.sensors[0].alarms.clone();
    let bad = set_alarms(vec![alarm(Limit::High, 90.0), alarm(Limit::HighHigh, 80.0)]);
    assert!(run(&mut p, bad).is_err(), "HH debajo de H");
    let good = vec![alarm(Limit::Low, 5.0), alarm(Limit::High, 90.0)];
    assert_eq!(run(&mut p, set_alarms(good.clone())), Ok(()));
    assert_eq!(p.project.sensors[0].alarms, good);
    assert!(matches!(
        kinds(&p).last(),
        Some(EventKind::Safety(SafetyEvent::AlarmsChanged {
            count: 2,
            ..
        }))
    ));
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(p.project.sensors[0].alarms, before);
}

#[test]
fn editing_alarms_needs_its_permission() {
    let mut project = crate::test_support::store_project();
    project.interlocks.clear();
    let mut p = Plant::new(project, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let who = |u: &str| crate::test_support::user(u);
    let cmd = set_alarms(vec![alarm(Limit::High, 90.0)]);
    let denied = p.execute(cmd.clone(), who("operador"), Timestamp::UNIX_EPOCH);
    assert!(matches!(denied, Err(CommandError::Denied { .. })));
    assert!(
        p.execute(cmd, who("supervisor"), Timestamp::UNIX_EPOCH)
            .is_ok()
    );
}

fn heater(p: &Plant) -> Interlock {
    p.project.interlocks[0].clone()
}

fn save(p: &mut Plant, il: Interlock) {
    let cmd = Command::Edit(EditCommand::SetInterlock {
        interlock: Box::new(il),
    });
    assert_eq!(run(p, cmd), Ok(()));
}

fn heater_on(p: &mut Plant) -> Result<(), CommandError> {
    run(
        p,
        Command::TurnOn {
            equipment_id: id("eh-101"),
        },
    )
}

#[test]
fn new_interlock_gets_an_id_and_delay_postpones_the_trip() {
    let mut p = plant_with(vec![], vec![]);
    let mut il = heater(&p);
    il.id = ElementId::default();
    il.description = "con retardo".into();
    il.delay_s = 3.0;
    save(&mut p, il);
    assert_eq!(p.project.interlocks[1].id, id("il-002"));
    p.project.interlocks.remove(0);
    tick(&mut p, 20.0);
    assert_eq!(heater_on(&mut p), Ok(()));
    for _ in 0..3 {
        tick(&mut p, 99.0);
        assert_eq!(
            state(&p, "eh-101"),
            Some(EquipmentState::On),
            "dentro del retardo"
        );
    }
    assert!(matches!(
        p.interlock_state(&heater(&p)),
        InterlockStatus::Pending(_)
    ));
    tick(&mut p, 99.0);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Blocked));
    assert!(matches!(
        p.interlock_state(&heater(&p)),
        InterlockStatus::Tripped(_)
    ));
}

#[test]
fn latch_needs_a_manual_reset_once_conditions_are_back() {
    let mut p = plant_with(vec![], vec![]);
    let mut il = heater(&p);
    il.latch = true;
    save(&mut p, il);
    tick(&mut p, 20.0);
    assert_eq!(heater_on(&mut p), Ok(()));
    tick(&mut p, 99.0);
    let reset = Command::Interlock(InterlockCommand::Reset {
        interlock_id: id("il-001"),
    });
    assert!(run(&mut p, reset.clone()).is_err(), "todavía caliente");
    tick(&mut p, 20.0);
    assert_eq!(
        state(&p, "eh-101"),
        Some(EquipmentState::Blocked),
        "sigue enclavado"
    );
    assert!(heater_on(&mut p).is_err());
    assert_eq!(
        p.interlock_state(&heater(&p)),
        InterlockStatus::Latched { ready: true }
    );
    assert_eq!(run(&mut p, reset), Ok(()));
    tick(&mut p, 20.0);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
}

#[test]
fn any_combination_and_bypass_with_reason_that_expires() {
    let mut p = plant_with(vec![], vec![]);
    let mut il = heater(&p);
    il.combine = Combine::Any;
    il.conditions.push(at_least(110.0));
    save(&mut p, il);
    tick(&mut p, 20.0);
    assert_eq!(heater_on(&mut p), Ok(()), "basta una");
    run(
        &mut p,
        Command::TurnOff {
            equipment_id: id("eh-101"),
        },
    )
    .unwrap_or_default();
    tick(&mut p, 99.0);
    assert!(heater_on(&mut p).is_err(), "ninguna se cumple");
    let bypass = |reason: &str| {
        Command::Interlock(InterlockCommand::Bypass {
            interlock_id: id("il-001"),
            reason: reason.into(),
            duration_s: 2.0,
        })
    };
    assert!(run(&mut p, bypass(" ")).is_err(), "sin motivo");
    assert_eq!(run(&mut p, bypass("prueba de la resistencia")), Ok(()));
    assert_eq!(p.interlock_state(&heater(&p)), InterlockStatus::Bypassed);
    assert_eq!(heater_on(&mut p), Ok(()));
    tick(&mut p, 99.0);
    tick(&mut p, 99.0);
    assert!(heater(&p).bypass.is_none(), "venció");
    assert!(kinds(&p).iter().any(|k| matches!(
        k,
        EventKind::Safety(SafetyEvent::BypassEnded { expired: true })
    )));
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Blocked));
}

#[test]
fn sensor_on_a_pipe_goes_with_it_unless_a_rule_uses_it() {
    let mut p = plant_with(vec![], vec![]);
    let mount = Command::Edit(EditCommand::AddSensorOnPipe {
        instrument_id: id("inst-flujo-magnetico"),
        connection_id: id("l-1"),
        at_pct: 30.0,
    });
    assert_eq!(run(&mut p, mount), Ok(()));
    let ft = p
        .project
        .sensors
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("sin sensor"));
    assert_eq!(
        (ft.tag.as_str(), ft.equipment_id.0.as_str()),
        ("FT-101", "tk-101")
    );
    assert_eq!(ft.pipe.as_ref().map(|m| m.at_pct), Some(30.0));
    let mut il = heater(&p);
    il.conditions = vec![Condition::SensorAtMost {
        sensor_id: ft.id.clone(),
        value: 1.0,
    }];
    save(&mut p, il);
    let cut = Command::Edit(EditCommand::Disconnect {
        connection_id: id("l-1"),
    });
    assert!(
        run(&mut p, cut.clone()).is_err(),
        "el interbloqueo usa FT-101"
    );
    p.project.interlocks.clear();
    assert_eq!(run(&mut p, cut), Ok(()));
    assert!(p.project.sensor(&ft.id).is_none());
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert!(p.project.sensor(&ft.id).is_some(), "deshacer lo devuelve");
}

#[test]
fn calibration_is_recorded_with_before_and_after() {
    let mut p = plant_with(vec![], vec![]);
    let cal = Command::Calibrate {
        sensor_id: id("tt-101"),
        offset: 0.3,
        gain: 1.02,
    };
    assert_eq!(run(&mut p, cal), Ok(()));
    let s = &p.project.sensors[0];
    assert_eq!((s.offset, s.gain), (0.3, 1.02));
    assert_eq!(s.calibration.as_ref().map(|c| c.to), Some((0.3, 1.02)));
    assert!(
        run(
            &mut p,
            Command::Calibrate {
                sensor_id: id("tt-101"),
                offset: 0.0,
                gain: 0.0
            }
        )
        .is_err()
    );
}
