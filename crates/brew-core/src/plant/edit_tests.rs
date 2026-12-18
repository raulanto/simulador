//! Pruebas de edición del plano: catálogo, mover, redimensionar, conectar, quitar y deshacer.

use super::*;
use crate::command::EditCommand;
use crate::connection::PortRef;
use crate::equipment::{EquipmentKind, EquipmentState};
use crate::test_support::project;
use crate::units::{PositionMm, SizeMm};

fn plant() -> Plant {
    match Plant::new(project(), Timestamp::UNIX_EPOCH) {
        Ok(p) => p,
        Err(e) => panic!("proyecto inválido: {e}"),
    }
}

fn run(plant: &mut Plant, command: Command) -> Result<Event, CommandError> {
    plant
        .execute(command, UserId("ana".into()), Timestamp::UNIX_EPOCH)
        .cloned()
}

fn edit(plant: &mut Plant, command: EditCommand) -> Result<Event, CommandError> {
    run(plant, Command::Edit(command))
}

fn end(element: &str, port: &str) -> PortRef {
    PortRef {
        element_id: ElementId::new(element),
        port_id: port.into(),
    }
}

fn tk101() -> ElementId {
    ElementId::new("tk-101")
}

#[test]
fn add_from_catalog_snaps_and_logs_on_the_new_element() {
    let mut p = plant();
    let add = EditCommand::AddEquipment {
        component_id: crate::catalog::base_id(EquipmentKind::Pump),
        position: PositionMm {
            x: 1012.0,
            y: 488.0,
        },
    };
    let event = edit(&mut p, add).map_err(|e| e.to_string());
    let Ok(event) = event else {
        panic!("rechazado: {event:?}")
    };
    let pump = ElementId::new("p-101");
    assert_eq!(event.source_id, pump);
    let added = p
        .project
        .equipment(&pump)
        .map(|e| (e.tag.clone(), e.position));
    assert_eq!(
        added,
        Some((
            "P-101".into(),
            PositionMm {
                x: 1000.0,
                y: 500.0
            }
        ))
    );
    assert_eq!(p.project.validate(), Ok(()));
}

#[test]
fn move_undo_and_redo_restore_positions() {
    let mut p = plant();
    let to = PositionMm { x: 333.0, y: -20.0 };
    let _ = edit(
        &mut p,
        EditCommand::MoveEquipment {
            equipment_id: tk101(),
            to,
        },
    );
    let at = |p: &Plant| p.project.equipment(&tk101()).map(|e| e.position);
    assert_eq!(at(&p), Some(PositionMm { x: 350.0, y: 0.0 }));

    let undone = run(&mut p, Command::Undo);
    assert_eq!(at(&p), Some(PositionMm { x: 0.0, y: 0.0 }));
    assert!(matches!(
        undone.map(|e| e.kind),
        Ok(EventKind::Undone(inner)) if matches!(*inner, EventKind::EquipmentMoved { .. })
    ));
    let _ = run(&mut p, Command::Redo);
    assert_eq!(at(&p), Some(PositionMm { x: 350.0, y: 0.0 }));
    // Todo quedó en la bitácora del equipo: mover, deshacer, rehacer.
    assert_eq!(p.log().for_source(&tk101()).count(), 3);
}

#[test]
fn resize_keeps_at_least_one_grid_step() {
    let mut p = plant();
    let size = SizeMm {
        width: 5.0,
        height: 612.0,
    };
    let _ = edit(
        &mut p,
        EditCommand::ResizeEquipment {
            equipment_id: tk101(),
            size,
        },
    );
    let size = p.project.equipment(&tk101()).map(|e| e.size);
    assert_eq!(
        size,
        Some(SizeMm {
            width: 50.0,
            height: 600.0
        })
    );
}

#[test]
fn connect_validates_ports_and_disconnect_undoes() {
    let mut p = plant();
    let wrong_way = EditCommand::Connect {
        from: end("tk-102", "in"),
        to: end("tk-101", "out"),
    };
    assert_eq!(
        edit(&mut p, wrong_way).err(),
        Some(CommandError::IncompatiblePorts)
    );
    let taken = EditCommand::Connect {
        from: end("tk-101", "out"),
        to: end("tk-102", "in"),
    };
    assert!(matches!(
        edit(&mut p, taken),
        Err(CommandError::InputTaken(..))
    ));
    let missing = EditCommand::Connect {
        from: end("tk-101", "nada"),
        to: end("tk-102", "in"),
    };
    assert!(matches!(
        edit(&mut p, missing),
        Err(CommandError::UnknownPort(..))
    ));

    let before = p.project.clone();
    let off = EditCommand::Disconnect {
        connection_id: ElementId::new("l-1"),
    };
    assert!(edit(&mut p, off).is_ok());
    assert!(p.project.connections.is_empty());
    let reconnect = EditCommand::Connect {
        from: end("tk-101", "out"),
        to: end("tk-102", "in"),
    };
    let made = edit(&mut p, reconnect).map(|e| e.source_id);
    assert_eq!(made, Ok(ElementId::new("l-001")));
    let _ = run(&mut p, Command::Undo);
    let _ = run(&mut p, Command::Undo);
    assert_eq!(p.project, before);
}

#[test]
fn remove_takes_sensors_and_pipes_and_undo_puts_them_back() {
    let mut p = plant();
    let before = p.project.clone();
    let remove = EditCommand::RemoveEquipment {
        equipment_id: tk101(),
    };
    assert!(edit(&mut p, remove.clone()).is_ok());
    assert!(p.project.equipment(&tk101()).is_none());
    assert!(p.project.sensors.is_empty());
    assert!(p.project.connections.is_empty());
    assert_eq!(p.project.validate(), Ok(()));
    let _ = run(&mut p, Command::Undo);
    assert_eq!(p.project, before);

    let _ = run(
        &mut p,
        Command::TurnOn {
            equipment_id: tk101(),
        },
    );
    assert_eq!(
        edit(&mut p, remove).err(),
        Some(CommandError::EquipmentRunning(tk101()))
    );
    assert_eq!(
        p.project.equipment(&tk101()).map(|e| e.state),
        Some(EquipmentState::On)
    );
}

#[test]
fn empty_history_is_rejected_and_new_edit_clears_redo() {
    let mut p = plant();
    assert_eq!(
        run(&mut p, Command::Undo).err(),
        Some(CommandError::NothingToUndo)
    );
    let last = p
        .log()
        .all()
        .last()
        .map(|e| (e.source_id.clone(), e.severity));
    assert_eq!(
        last,
        Some((ElementId::new(PLANT_SOURCE), Severity::Warning))
    );

    let to = PositionMm { x: 100.0, y: 0.0 };
    let _ = edit(
        &mut p,
        EditCommand::MoveEquipment {
            equipment_id: tk101(),
            to,
        },
    );
    let _ = run(&mut p, Command::Undo);
    assert!(p.history().can_redo());
    let _ = edit(
        &mut p,
        EditCommand::MoveEquipment {
            equipment_id: tk101(),
            to,
        },
    );
    assert!(!p.history().can_redo());
    assert_eq!(
        run(&mut p, Command::Redo).err(),
        Some(CommandError::NothingToRedo)
    );
}

#[test]
fn saving_a_sequence_validates_and_undoes() {
    use crate::sequence::{OnFail, Sequence, Step, StepAction};
    let sequence = |equipment: &str| Sequence {
        id: ElementId::new("sq-1"),
        name: "Trasvase".into(),
        steps: vec![Step {
            label: "Encender".into(),
            actions: vec![StepAction {
                equipment_id: ElementId::new(equipment),
                turn_on: true,
            }],
            advance: vec![],
            timeout_s: 0.0,
            on_fail: OnFail::Stop,
            ..Step::new("", Default::default(), "")
        }],
        start: None,
    };
    let mut p = plant();
    let bad = EditCommand::SetSequence {
        sequence: sequence("p-999"),
    };
    assert!(matches!(
        edit(&mut p, bad),
        Err(CommandError::InvalidSequence(_))
    ));
    let good = EditCommand::SetSequence {
        sequence: sequence("tk-101"),
    };
    assert!(edit(&mut p, good).is_ok());
    assert_eq!(p.project.sequences.len(), 1);
    assert!(run(&mut p, Command::Undo).is_ok());
    assert!(p.project.sequences.is_empty());
    assert!(run(&mut p, Command::Redo).is_ok());
    assert_eq!(p.project.sequences.len(), 1);
}
