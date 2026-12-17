//! Pruebas de secuencias: pasos, pausa, tiempo máximo y acción si fallan.

use super::run_tests::*;
use super::*;
use crate::sequence::{OnFail, RunStatus};

#[test]
fn sequence_runs_its_steps_to_the_end() {
    let mut p = plant_with(vec![heat_sequence(OnFail::Stop)], vec![]);
    tick(&mut p, 20.0);
    start(&mut p);
    assert_eq!(
        run(
            &mut p,
            Command::StartSequence {
                sequence_id: id("sq-1")
            }
        ),
        Err(CommandError::SequenceBusy)
    );
    tick(&mut p, 40.0);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::On));
    tick(&mut p, 61.0);
    assert_eq!(p.run().map(|r| r.step), Some(1));
    assert_eq!(run(&mut p, Command::PauseSequence), Ok(()));
    for _ in 0..5 {
        tick(&mut p, 61.0);
    }
    assert_eq!(p.run().map(|r| r.step), Some(1), "en pausa no avanza");
    assert_eq!(run(&mut p, Command::ResumeSequence), Ok(()));
    for _ in 0..4 {
        tick(&mut p, 61.0);
    }
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
    assert_eq!(status(&p), Some(RunStatus::Finished));
}

#[test]
fn timeout_stops_and_turns_off_what_it_started() {
    let mut p = plant_with(vec![heat_sequence(OnFail::Stop)], vec![]);
    tick(&mut p, 20.0);
    start(&mut p);
    for _ in 0..5 {
        tick(&mut p, 30.0);
    }
    assert_eq!(status(&p), Some(RunStatus::Failed));
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
}

#[test]
fn timeout_can_skip_or_ask_the_operator() {
    let mut p = plant_with(vec![heat_sequence(OnFail::Skip)], vec![]);
    tick(&mut p, 20.0);
    start(&mut p);
    for _ in 0..5 {
        tick(&mut p, 30.0);
    }
    assert_eq!(p.run().map(|r| r.step), Some(1));
    assert!(
        kinds(&p)
            .iter()
            .any(|k| matches!(k, EventKind::StepSkipped { .. }))
    );

    let mut p = plant_with(vec![heat_sequence(OnFail::AskOperator)], vec![]);
    tick(&mut p, 20.0);
    start(&mut p);
    for _ in 0..5 {
        tick(&mut p, 30.0);
    }
    assert_eq!(status(&p), Some(RunStatus::WaitingOperator));
    assert_eq!(run(&mut p, Command::ContinueSequence), Ok(()));
    assert_eq!(
        p.run().map(|r| (r.step, r.status)),
        Some((1, RunStatus::Running))
    );
    assert_eq!(run(&mut p, Command::AbortSequence), Ok(()));
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
}

#[test]
fn plan_is_locked_while_a_sequence_runs_and_reset_clears_it() {
    let mut p = plant_with(vec![heat_sequence(OnFail::Stop)], vec![]);
    tick(&mut p, 20.0);
    start(&mut p);
    tick(&mut p, 20.0);
    let remove = Command::Edit(crate::command::EditCommand::RemoveEquipment {
        equipment_id: id("tk-102"),
    });
    assert_eq!(run(&mut p, remove), Err(CommandError::SequenceBusy));
    assert_eq!(run(&mut p, Command::ResetSimulation), Ok(()));
    assert!(p.run().is_none());
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
    assert!(p.readings().is_empty());
    assert_eq!(at_least(60.0).describe(&p.project), "TT-101 ≥ 60 °C");
}
