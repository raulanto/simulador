//! Pruebas de los comandos de diseño: marco exacto, estilo, bloqueo y nombre, con deshacer.
//! Pruebas de los comandos de diseño: marco exacto, estilo, bloqueo y nombre, con deshacer.

use super::*;
use crate::command::EditCommand;
use crate::equipment::{EquipmentKind, EquipmentState};
use crate::style::{Color, Shape, Style};
use crate::test_support::{equipment, project};
use crate::units::{PositionMm, SizeMm};

pub(super) fn plant() -> Plant {
    let mut pr = project();
    // Una resistencia montada en TK-101, a 100 mm del borde izquierdo y 50 mm del fondo.
    let mut heater = equipment("eh-101", EquipmentKind::Heater, EquipmentState::Off, vec![]);
    heater.mounted_on = Some(ElementId::new("tk-101"));
    heater.position = PositionMm { x: 100.0, y: 350.0 };
    heater.size = SizeMm {
        width: 200.0,
        height: 100.0,
    };
    pr.equipment.push(heater);
    match Plant::new(pr, Timestamp::UNIX_EPOCH) {
        Ok(p) => p,
        Err(e) => panic!("proyecto inválido: {e}"),
    }
}

pub(super) fn edit(plant: &mut Plant, command: EditCommand) -> Result<Event, CommandError> {
    plant
        .execute(
            Command::Edit(command),
            UserId("ana".into()),
            Timestamp::UNIX_EPOCH,
        )
        .cloned()
}

pub(super) fn undo(plant: &mut Plant) {
    let r = plant.execute(Command::Undo, UserId("ana".into()), Timestamp::UNIX_EPOCH);
    assert!(r.is_ok(), "{r:?}");
}

pub(super) fn id(s: &str) -> ElementId {
    ElementId::new(s)
}

pub(super) fn frame_of(p: &Plant, e: &str) -> Option<(PositionMm, SizeMm)> {
    p.project.equipment(&id(e)).map(|e| (e.position, e.size))
}

pub(super) fn pos(x: f64, y: f64) -> PositionMm {
    PositionMm { x, y }
}

pub(super) fn size(width: f64, height: f64) -> SizeMm {
    SizeMm { width, height }
}

#[test]
fn set_frame_is_exact_and_undoable() {
    let mut p = plant();
    let set = EditCommand::SetFrame {
        equipment_id: id("tk-101"),
        position: pos(12.5, 7.0),
        size: size(401.0, 333.3),
    };
    let event = edit(&mut p, set);
    assert!(matches!(
        event.map(|e| e.kind),
        Ok(EventKind::EquipmentFramed { .. })
    ));
    assert_eq!(
        frame_of(&p, "tk-101"),
        Some((pos(12.5, 7.0), size(401.0, 333.3)))
    );
    undo(&mut p);
    assert_eq!(
        frame_of(&p, "tk-101"),
        Some((pos(0.0, 0.0), size(400.0, 500.0)))
    );
    let bad = EditCommand::SetFrame {
        equipment_id: id("tk-101"),
        position: pos(0.0, 0.0),
        size: size(0.0, 10.0),
    };
    assert_eq!(edit(&mut p, bad).err(), Some(CommandError::InvalidFrame));
}

#[test]
fn style_changes_are_validated_and_undone() {
    let mut p = plant();
    let style = Style {
        shape: Shape::Cone,
        fill: Color::parse("#cc8800"),
        opacity: 0.8,
        ..Style::default()
    };
    assert!(
        edit(
            &mut p,
            EditCommand::SetStyle {
                equipment_id: id("tk-101"),
                style: style.clone()
            }
        )
        .is_ok()
    );
    assert_eq!(
        p.project.equipment(&id("tk-101")).map(|e| e.style.clone()),
        Some(style)
    );
    undo(&mut p);
    assert_eq!(
        p.project.equipment(&id("tk-101")).map(|e| e.style.clone()),
        Some(Style::default())
    );
    let bad = Style {
        opacity: 2.0,
        ..Style::default()
    };
    assert!(matches!(
        edit(
            &mut p,
            EditCommand::SetStyle {
                equipment_id: id("tk-101"),
                style: bad
            }
        ),
        Err(CommandError::InvalidStyle(_))
    ));
}

#[test]
fn locked_equipment_cannot_move_resize_or_be_removed() {
    let mut p = plant();
    let locked = Style {
        locked: true,
        ..Style::default()
    };
    assert!(
        edit(
            &mut p,
            EditCommand::SetStyle {
                equipment_id: id("tk-102"),
                style: locked
            }
        )
        .is_ok()
    );
    let tries = [
        EditCommand::MoveEquipment {
            equipment_id: id("tk-102"),
            to: pos(500.0, 0.0),
        },
        EditCommand::ResizeEquipment {
            equipment_id: id("tk-102"),
            size: size(100.0, 100.0),
        },
        EditCommand::SetFrame {
            equipment_id: id("tk-102"),
            position: pos(1.0, 1.0),
            size: size(1.0, 1.0),
        },
        EditCommand::RemoveEquipment {
            equipment_id: id("tk-102"),
        },
    ];
    for t in tries {
        assert_eq!(
            edit(&mut p, t).err(),
            Some(CommandError::Locked("TK-102".into()))
        );
    }
    assert!(p.project.equipment(&id("tk-102")).is_some());
}

#[test]
fn rename_requires_a_unique_tag() {
    let mut p = plant();
    let ok = edit(
        &mut p,
        EditCommand::Rename {
            equipment_id: id("tk-101"),
            tag: " HLT-1 ".into(),
        },
    );
    assert!(matches!(ok.map(|e| e.kind), Ok(EventKind::Renamed { .. })));
    assert_eq!(
        p.project.equipment(&id("tk-101")).map(|e| e.tag.as_str()),
        Some("HLT-1")
    );
    let taken = edit(
        &mut p,
        EditCommand::Rename {
            equipment_id: id("tk-101"),
            tag: "tk-102".into(),
        },
    );
    assert!(matches!(taken, Err(CommandError::InvalidTag(_))));
    assert!(matches!(
        edit(
            &mut p,
            EditCommand::Rename {
                equipment_id: id("tk-101"),
                tag: "  ".into()
            }
        ),
        Err(CommandError::InvalidTag(_))
    ));
}
