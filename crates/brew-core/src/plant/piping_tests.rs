//! Edición de tuberías: especificación con deshacer, clases, partir una línea con un equipo y
//! la especificación que recibe una conexión nueva.

use super::Plant;
use super::run_tests::run;
use crate::command::{Command, EditCommand};
use crate::connection::{PortDirection, PortKind};
use crate::equipment::{EquipmentKind, EquipmentState};
use crate::id::ElementId;
use crate::piping::{PipeClass, Service, check};
use crate::test_support::{equipment, port, project};

fn id(s: &str) -> ElementId {
    ElementId::new(s)
}

fn plant() -> Plant {
    let mut p = project();
    p.equipment.push(equipment(
        "xv-1",
        EquipmentKind::Valve,
        EquipmentState::Off,
        vec![
            port("in", PortKind::Fluid, PortDirection::In),
            port("out", PortKind::Fluid, PortDirection::Out),
        ],
    ));
    p.equipment.push(equipment(
        "tk-103",
        EquipmentKind::Tank,
        EquipmentState::Off,
        vec![port("in", PortKind::Fluid, PortDirection::In)],
    ));
    Plant::new(p, jiff::Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

fn edit(p: &mut Plant, e: EditCommand) -> Result<(), crate::CommandError> {
    run(p, Command::Edit(e))
}

#[test]
fn spec_is_validated_saved_and_undone() {
    let mut p = plant();
    let mut spec = p.project.connections[0].spec.clone().unwrap_or_default();
    spec.dn = 7;
    let bad = EditCommand::SetPipeSpec {
        connection_id: id("l-1"),
        spec: Box::new(spec.clone()),
    };
    assert!(edit(&mut p, bad).is_err());
    spec.dn = 40;
    spec.service = Service::Beer;
    let ok = EditCommand::SetPipeSpec {
        connection_id: id("l-1"),
        spec: Box::new(spec),
    };
    assert_eq!(edit(&mut p, ok), Ok(()));
    let line = &p.project.connections[0];
    assert_eq!(
        p.project.designation(line).as_deref(),
        Some("DN40-CER-001-SS316L-N")
    );
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(
        p.project.connections[0].spec.as_ref().map(|s| s.dn),
        Some(25)
    );
}

#[test]
fn classes_are_saved_and_a_used_one_is_not_removed() {
    let mut p = plant();
    let used = EditCommand::RemovePipeClass {
        class_id: id("pc-ss316l-san"),
    };
    assert!(edit(&mut p, used).is_err());
    let mut class: PipeClass = p.project.pipe_classes[0].clone();
    class.id = id("pc-nueva");
    let repeated = EditCommand::SetPipeClass {
        class: Box::new(class.clone()),
    };
    assert!(edit(&mut p, repeated).is_err(), "código repetido");
    class.code = "SS316X".into();
    let new = EditCommand::SetPipeClass {
        class: Box::new(class),
    };
    assert_eq!(edit(&mut p, new), Ok(()));
    let gone = EditCommand::RemovePipeClass {
        class_id: id("pc-nueva"),
    };
    assert_eq!(edit(&mut p, gone), Ok(()));
}

#[test]
fn split_inserts_a_valve_and_undo_restores_the_line() {
    let mut p = plant();
    let split = EditCommand::SplitPipe {
        connection_id: id("l-1"),
        equipment_id: id("xv-1"),
    };
    assert_eq!(edit(&mut p, split.clone()), Ok(()));
    let c = &p.project.connections;
    assert_eq!(c.len(), 2);
    assert_eq!(c[0].id, id("l-1"));
    assert_eq!(c[0].to.element_id, id("xv-1"));
    assert_eq!(c[1].from.element_id, id("xv-1"));
    assert_eq!(c[1].to.element_id, id("tk-102"));
    assert!(c[1].spec.as_ref().is_some_and(|s| s.number == 2));
    assert!(edit(&mut p, split).is_err(), "la válvula ya está conectada");
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(p.project.connections.len(), 1);
    assert_eq!(p.project.connections[0].to.element_id, id("tk-102"));
}

#[test]
fn join_merges_two_lines_through_an_equipment_and_undo_splits_them_again() {
    let mut p = plant();
    let split = EditCommand::SplitPipe {
        connection_id: id("l-1"),
        equipment_id: id("xv-1"),
    };
    assert_eq!(edit(&mut p, split), Ok(()));
    let second = p.project.connections[1].id.clone();
    let wrong = EditCommand::JoinPipes {
        connection_id: second.clone(),
        next: id("l-1"),
    };
    assert!(edit(&mut p, wrong).is_err(), "no siguen el mismo sentido");
    let join = EditCommand::JoinPipes {
        connection_id: id("l-1"),
        next: second,
    };
    assert_eq!(edit(&mut p, join), Ok(()));
    let c = &p.project.connections;
    assert_eq!(c.len(), 1);
    assert_eq!(
        (c[0].id.clone(), c[0].to.element_id.clone()),
        (id("l-1"), id("tk-102"))
    );
    assert_eq!(run(&mut p, Command::Undo), Ok(()));
    assert_eq!(p.project.connections.len(), 2);
}

#[test]
fn a_new_connection_gets_a_numbered_spec_from_its_ends() {
    let mut p = plant();
    let end = |e: &str, port: &str| crate::connection::PortRef {
        element_id: id(e),
        port_id: port.into(),
    };
    let connect = EditCommand::Connect {
        from: end("xv-1", "out"),
        to: end("tk-103", "in"),
    };
    assert_eq!(edit(&mut p, connect), Ok(()));
    let line = p.project.connections.last().cloned();
    let spec = line.as_ref().and_then(|c| c.spec.clone());
    assert!(
        spec.as_ref()
            .is_some_and(|s| s.service == Service::Water && s.number == 1)
    );
    assert_eq!(
        line.and_then(|c| p.project.designation(&c)).as_deref(),
        Some("DN25-AGF-001-PVC-N")
    );
    let errors = check::problems(&p.project)
        .into_iter()
        .filter(|x| x.level == check::Level::Error)
        .count();
    assert_eq!(errors, 0);
}
