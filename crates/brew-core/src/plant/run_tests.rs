//! Pruebas de operación en marcha: interbloqueos, alertas, paro, modo y etapas.
//! Sus ayudantes los usan también las pruebas de secuencias.

use super::*;
use crate::condition::Condition;
use crate::equipment::EquipmentKind;
use crate::interlock::Interlock;
use crate::project::Mode;
use crate::sequence::{OnFail, RunStatus, Sequence, Step, StepAction};
use crate::stage::StageRule;
use crate::test_support::{equipment, project};

pub(super) const T0: Timestamp = Timestamp::UNIX_EPOCH;

pub(super) fn id(s: &str) -> ElementId {
    ElementId::new(s)
}

fn at_most(value: f64) -> Condition {
    Condition::SensorAtMost {
        sensor_id: id("tt-101"),
        value,
    }
}

pub(super) fn at_least(value: f64) -> Condition {
    Condition::SensorAtLeast {
        sensor_id: id("tt-101"),
        value,
    }
}

/// Ollas del fixture más una resistencia que no enciende sobre 95 °C.
pub(super) fn plant_with(sequences: Vec<Sequence>, stages: Vec<StageRule>) -> Plant {
    let mut p = project();
    p.equipment.push(equipment(
        "eh-101",
        EquipmentKind::Heater,
        EquipmentState::Off,
        vec![],
    ));
    p.interlocks.push(Interlock {
        equipment_id: id("eh-101"),
        description: "sin sobretemperatura".into(),
        conditions: vec![at_most(95.0)],
        id: ElementId::new("il-001"),
        ..Default::default()
    });
    p.sequences = sequences;
    p.stages = stages;
    match Plant::new(p, T0) {
        Ok(plant) => plant,
        Err(e) => panic!("proyecto inválido: {e}"),
    }
}

fn plant() -> Plant {
    plant_with(vec![], vec![])
}

pub(super) fn tick(plant: &mut Plant, temperature: f64) {
    plant.tick(1.0, Readings::from([(id("tt-101"), temperature)]), T0);
}

pub(super) fn run(plant: &mut Plant, command: Command) -> Result<(), CommandError> {
    plant
        .execute(command, UserId("operador".into()), T0)
        .map(|_| ())
}

fn heater_on() -> Command {
    Command::TurnOn {
        equipment_id: id("eh-101"),
    }
}

pub(super) fn state(plant: &Plant, of: &str) -> Option<EquipmentState> {
    plant.project.equipment(&id(of)).map(|e| e.state)
}

pub(super) fn kinds(plant: &Plant) -> Vec<&EventKind> {
    plant.log().all().iter().map(|e| &e.kind).collect()
}

#[test]
fn interlock_refuses_start_then_trips_and_clears() {
    let mut p = plant();
    assert!(
        matches!(run(&mut p, heater_on()), Err(CommandError::Interlock(..))),
        "sin lectura"
    );
    tick(&mut p, 20.0);
    assert_eq!(run(&mut p, heater_on()), Ok(()));
    tick(&mut p, 97.0);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Blocked));
    assert!(
        kinds(&p)
            .iter()
            .any(|k| matches!(k, EventKind::InterlockTripped { .. }))
    );
    tick(&mut p, 50.0);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
    assert!(matches!(
        kinds(&p).last(),
        Some(EventKind::InterlockCleared)
    ));
}

#[test]
fn critical_alert_trips_dependent_interlock() {
    let mut p = plant();
    p.project.interlocks[0].conditions = vec![at_most(500.0)];
    tick(&mut p, 20.0);
    assert_eq!(run(&mut p, heater_on()), Ok(()));
    for _ in 0..4 {
        tick(&mut p, 105.0);
    }
    assert!(p.alerts().has_open_critical(&id("tt-101")));
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Blocked));
    // Reconocer no la resuelve: el interbloqueo sigue hasta que baje.
    let alert_id = p.alerts().all()[1].id.clone();
    assert_eq!(
        run(
            &mut p,
            Command::AcknowledgeAlert {
                alert_id: alert_id.clone()
            }
        ),
        Ok(())
    );
    assert_eq!(
        p.alerts().all()[1].state,
        crate::alert::AlertState::Acknowledged
    );
    assert!(run(&mut p, Command::AcknowledgeAlert { alert_id }).is_err());
    tick(&mut p, 105.0);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Blocked));
    tick(&mut p, 60.0);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
}

#[test]
fn emergency_stop_turns_everything_off_until_reset() {
    let mut p = plant();
    tick(&mut p, 20.0);
    assert_eq!(run(&mut p, heater_on()), Ok(()));
    assert_eq!(run(&mut p, Command::EmergencyStop), Ok(()));
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
    assert_eq!(
        p.log().all().last().map(|e| e.severity),
        Some(Severity::Critical)
    );
    assert_eq!(run(&mut p, heater_on()), Err(CommandError::EmergencyActive));
    assert_eq!(run(&mut p, Command::ResetEmergency), Ok(()));
    assert_eq!(run(&mut p, heater_on()), Ok(()));
}

#[test]
fn real_mode_does_not_operate() {
    let mut p = plant();
    tick(&mut p, 20.0);
    assert_eq!(run(&mut p, heater_on()), Ok(()));
    assert_eq!(run(&mut p, Command::SetMode { mode: Mode::Real }), Ok(()));
    assert_eq!(
        state(&p, "eh-101"),
        Some(EquipmentState::Off),
        "al pasar a real se apaga todo"
    );
    assert_eq!(run(&mut p, heater_on()), Err(CommandError::RealMode));
}

pub(super) fn heat_sequence(on_fail: OnFail) -> Sequence {
    Sequence {
        id: id("sq-1"),
        name: "Calentar".into(),
        steps: vec![
            Step {
                label: "Calentar a 60 °C".into(),
                actions: vec![StepAction {
                    equipment_id: id("eh-101"),
                    turn_on: true,
                }],
                advance: vec![at_least(60.0)],
                timeout_s: 5.0,
                on_fail,
                ..Step::new("", Default::default(), "")
            },
            Step {
                label: "Reposo".into(),
                actions: vec![StepAction {
                    equipment_id: id("eh-101"),
                    turn_on: false,
                }],
                advance: vec![Condition::ElapsedAtLeast { seconds: 2.0 }],
                timeout_s: 0.0,
                on_fail: OnFail::Stop,
                ..Step::new("", Default::default(), "")
            },
        ],
        start: None,
    }
}

pub(super) fn start(p: &mut Plant) {
    assert_eq!(
        run(
            p,
            Command::StartSequence {
                sequence_id: id("sq-1")
            }
        ),
        Ok(())
    );
}

pub(super) fn status(p: &Plant) -> Option<RunStatus> {
    p.run().map(|r| r.status)
}

#[test]
fn stage_advances_on_its_conditions_or_when_forced() {
    let rules = vec![
        StageRule {
            stage: Stage::E0Preparation,
            entry: vec![],
            exit: vec![at_least(30.0)],
        },
        StageRule {
            stage: Stage::E1WaterHeating,
            entry: vec![Condition::NoEquipmentFault],
            exit: vec![Condition::ElapsedAtLeast { seconds: 3.0 }],
        },
    ];
    let mut p = plant_with(vec![], rules);
    tick(&mut p, 20.0);
    assert_eq!(p.stage, Stage::E0Preparation);
    assert_eq!(p.stage_progress(), (0, 1));
    let list = p.stage_checklist();
    assert_eq!(list.len(), 1);
    assert!(list[0].1.is_err(), "la condición aún falta, con su motivo");
    tick(&mut p, 35.0);
    assert_eq!(p.stage, Stage::E1WaterHeating);
    for _ in 0..3 {
        tick(&mut p, 35.0);
    }
    assert_eq!(
        p.stage,
        Stage::E2Mashing,
        "salida de E1 cumplida y E2 sin regla de entrada"
    );
    tick(&mut p, 35.0);
    assert_eq!(
        p.stage,
        Stage::E2Mashing,
        "E2 sin regla solo avanza forzada"
    );
    assert_eq!(
        run(
            &mut p,
            Command::ForceStage {
                stage: Stage::E8ReadyForPackaging
            }
        ),
        Ok(())
    );
    assert!(matches!(
        kinds(&p).last(),
        Some(EventKind::StageChanged { forced: true, .. })
    ));
}
