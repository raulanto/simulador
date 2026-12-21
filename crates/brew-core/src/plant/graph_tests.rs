//! Secuencias como grafo: decisión con rama «No», reintentos, salida por «No» al fallar,
//! nodo de autorización y edición de secuencias y parámetros.

use super::run_tests::*;
use super::*;
use crate::EditCommand;
use crate::sequence::{Next, OnFail, RunStatus, Sequence, Step, StepKind};

fn step(id: &str, kind: StepKind, label: &str) -> Step {
    Step::new(id, kind, label)
}

fn seq(steps: Vec<Step>) -> Sequence {
    Sequence {
        id: id("sq-1"),
        name: "Grafo".into(),
        steps,
        start: None,
    }
}

fn labels_started(p: &Plant) -> Vec<String> {
    p.log()
        .all()
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::StepStarted { label, .. } => Some(label.clone()),
            _ => None,
        })
        .collect()
}

/// ¿Caliente? Sí → «Caliente», No → «Frío»; las dos ramas terminan.
fn decision() -> Sequence {
    let mut ask = step("d", StepKind::Decision, "¿Caliente?");
    ask.advance = vec![at_least(60.0)];
    ask.next = Next::To(id("si"));
    ask.fail_to = Some(id("no"));
    let mut hot = step("si", StepKind::Data, "Caliente");
    hot.next = Next::End;
    let cold = step("no", StepKind::Data, "Frío");
    seq(vec![ask, hot, cold])
}

#[test]
fn decision_follows_yes_or_no() {
    for (temperature, branch) in [(70.0, "Caliente"), (20.0, "Frío")] {
        let mut p = plant_with(vec![decision()], vec![]);
        tick(&mut p, temperature);
        start(&mut p);
        for _ in 0..4 {
            tick(&mut p, temperature);
        }
        assert_eq!(labels_started(&p), ["¿Caliente?", branch]);
        assert_eq!(status(&p), Some(RunStatus::Finished));
    }
}

#[test]
fn retry_repeats_the_step_then_stops() {
    let mut s = step("a", StepKind::Data, "Esperar 60 °C");
    s.advance = vec![at_least(60.0)];
    s.timeout_s = 2.0;
    s.on_fail = OnFail::Retry;
    s.retries = 2;
    let mut p = plant_with(vec![seq(vec![s])], vec![]);
    tick(&mut p, 20.0);
    start(&mut p);
    for _ in 0..12 {
        tick(&mut p, 20.0);
    }
    let retried = kinds(&p)
        .iter()
        .filter(|k| matches!(k, EventKind::StepRetried { .. }))
        .count();
    assert_eq!(retried, 2);
    assert_eq!(status(&p), Some(RunStatus::Failed));
    assert_eq!(p.run().and_then(|r| r.failed), Some(0));
}

#[test]
fn failing_with_goto_takes_the_no_branch() {
    let mut s = step("a", StepKind::Data, "Esperar 60 °C");
    s.advance = vec![at_least(60.0)];
    s.timeout_s = 2.0;
    s.on_fail = OnFail::Goto;
    s.next = Next::End;
    s.fail_to = Some(id("b"));
    let mut p = plant_with(
        vec![seq(vec![s, step("b", StepKind::Data, "Avisar")])],
        vec![],
    );
    tick(&mut p, 20.0);
    start(&mut p);
    for _ in 0..5 {
        tick(&mut p, 20.0);
    }
    assert_eq!(labels_started(&p), ["Esperar 60 °C", "Avisar"]);
    assert!(
        kinds(&p)
            .iter()
            .any(|k| matches!(k, EventKind::StepBranched { .. }))
    );
    assert_eq!(status(&p), Some(RunStatus::Finished));
}

#[test]
fn authorization_waits_for_someone_who_may_authorize() {
    use crate::auth::{default_roles, default_users};
    let mut p = plant_with(
        vec![seq(vec![step("a", StepKind::Authorization, "Visto bueno")])],
        vec![],
    );
    p.project.roles = default_roles();
    p.project.users = default_users();
    tick(&mut p, 20.0);
    let as_user = |p: &mut Plant, c: Command, who: &str| {
        p.execute(c, crate::event::UserId(who.into()), T0)
            .map(|_| ())
    };
    assert!(
        as_user(
            &mut p,
            Command::StartSequence {
                sequence_id: id("sq-1")
            },
            "operador"
        )
        .is_ok()
    );
    tick(&mut p, 20.0);
    assert_eq!(status(&p), Some(RunStatus::WaitingAuthorization));
    assert!(matches!(
        as_user(&mut p, Command::ContinueSequence, "operador"),
        Err(CommandError::Denied { .. })
    ));
    assert!(as_user(&mut p, Command::ContinueSequence, "supervisor").is_ok());
    tick(&mut p, 20.0);
    assert_eq!(status(&p), Some(RunStatus::Finished));
}

#[test]
fn removing_a_node_bridges_its_links_and_the_chain_keeps_its_order() {
    let mut s = seq(vec![
        step("", StepKind::Data, "a"),
        step("", StepKind::Data, "b"),
        step("", StepKind::Data, "c"),
    ])
    .into_graph();
    assert_eq!(s.steps[2].next, Next::End);
    s.remove_step(&id("p2"));
    assert_eq!(s.steps[0].next, Next::To(id("p3")));
    s.remove_step(&id("p1"));
    assert_eq!(s.start, Some(id("p3")));
    assert!(s.validate_links().is_ok());
}

#[test]
fn bad_links_are_rejected_and_sequences_can_be_removed_and_restored() {
    let mut broken = decision();
    broken.steps[0].fail_to = Some(id("fantasma"));
    let mut p = plant_with(vec![], vec![]);
    let set = |s: Sequence| Command::Edit(EditCommand::SetSequence { sequence: s });
    assert!(matches!(
        run(&mut p, set(broken)),
        Err(CommandError::InvalidSequence(_))
    ));
    assert_eq!(run(&mut p, set(decision())), Ok(()));
    let remove = Command::Edit(EditCommand::RemoveSequence {
        sequence_id: id("sq-1"),
    });
    assert_eq!(run(&mut p, remove), Ok(()));
    assert!(p.project.sequences.is_empty());
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(p.project.sequences.len(), 1);
}

#[test]
fn sensor_and_power_parameters_are_edited_with_undo() {
    let mut p = plant_with(vec![], vec![]);
    let mut sensor = p.project.sensors[0].clone();
    sensor.alarms.clear();
    let set = |s| {
        Command::Edit(EditCommand::SetSensor {
            sensor: Box::new(s),
        })
    };
    assert_eq!(run(&mut p, set(sensor.clone())), Ok(()));
    assert!(p.project.sensors[0].alarms.is_empty());
    sensor.resolution = -1.0;
    assert!(matches!(
        run(&mut p, set(sensor)),
        Err(CommandError::InvalidParameter(_))
    ));
    let power = |w| {
        Command::Edit(EditCommand::SetPower {
            equipment_id: id("eh-101"),
            power_w: w,
        })
    };
    assert_eq!(run(&mut p, power(Some(3500.0))), Ok(()));
    assert!(matches!(
        run(&mut p, power(Some(-1.0))),
        Err(CommandError::InvalidParameter(_))
    ));
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(
        p.project.equipment(&id("eh-101")).and_then(|e| e.power_w),
        None
    );
}
