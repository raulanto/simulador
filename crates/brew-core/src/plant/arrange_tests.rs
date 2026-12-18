//! Pruebas de capas, duplicar, restricciones de lo montado y lotes, con deshacer.

use super::design_tests::{edit, frame_of, id, plant, pos, size, undo};
use super::*;
use crate::command::EditCommand;
use crate::style::{Color, Constraints, Pin, PipeStyle, Style};

#[test]
fn restack_reorders_and_undoes() {
    let mut p = plant();
    let order = vec![id("eh-101"), id("tk-102"), id("tk-101")];
    assert!(
        edit(
            &mut p,
            EditCommand::Restack {
                order: order.clone()
            }
        )
        .is_ok()
    );
    let now: Vec<ElementId> = p.project.equipment.iter().map(|e| e.id.clone()).collect();
    assert_eq!(now, order);
    undo(&mut p);
    assert_eq!(
        p.project.equipment.first().map(|e| e.id.clone()),
        Some(id("tk-101"))
    );
    let missing = EditCommand::Restack {
        order: vec![id("tk-101")],
    };
    assert_eq!(
        edit(&mut p, missing).err(),
        Some(CommandError::InvalidOrder)
    );
}

#[test]
fn duplicate_copies_style_with_a_new_tag() {
    let mut p = plant();
    let style = Style {
        fill: Color::parse("#112233"),
        locked: true,
        ..Style::default()
    };
    assert!(
        edit(
            &mut p,
            EditCommand::SetStyle {
                equipment_id: id("tk-101"),
                style
            }
        )
        .is_ok()
    );
    let dup = edit(
        &mut p,
        EditCommand::Duplicate {
            equipment_id: id("tk-101"),
            offset: pos(100.0, 0.0),
        },
    );
    let Ok(event) = dup else { panic!("{dup:?}") };
    let copy = p.project.equipment(&event.source_id).cloned();
    let Some(copy) = copy else {
        panic!("sin copia")
    };
    assert_eq!(copy.tag, "TK-103");
    assert_eq!(copy.position, pos(100.0, 0.0));
    assert_eq!(copy.style.fill, Color::parse("#112233"));
    assert!(!copy.style.locked);
    undo(&mut p);
    assert!(p.project.equipment(&event.source_id).is_none());
}

#[test]
fn mounted_equipment_follows_its_vessel_by_constraints() {
    let mut p = plant();
    // Sin restricciones la resistencia se queda donde está.
    let grow = |w, h| EditCommand::ResizeEquipment {
        equipment_id: id("tk-101"),
        size: size(w, h),
    };
    assert!(edit(&mut p, grow(400.0, 700.0)).is_ok());
    assert_eq!(
        frame_of(&p, "eh-101"),
        Some((pos(100.0, 350.0), size(200.0, 100.0)))
    );
    undo(&mut p);
    let pins = Constraints {
        across: Pin::Center,
        down: Pin::End,
    };
    assert!(
        edit(
            &mut p,
            EditCommand::SetConstraints {
                equipment_id: id("eh-101"),
                constraints: Some(pins)
            }
        )
        .is_ok()
    );
    // El recipiente crece 200 mm de alto y 200 de ancho: la resistencia queda centrada y al fondo.
    assert!(edit(&mut p, grow(600.0, 700.0)).is_ok());
    assert_eq!(
        frame_of(&p, "eh-101"),
        Some((pos(200.0, 550.0), size(200.0, 100.0)))
    );
    // Un solo deshacer devuelve las dos cosas.
    undo(&mut p);
    assert_eq!(
        frame_of(&p, "eh-101"),
        Some((pos(100.0, 350.0), size(200.0, 100.0)))
    );
    assert_eq!(
        frame_of(&p, "tk-101").map(|f| f.1),
        Some(size(400.0, 500.0))
    );
    // Al mover el recipiente, lo montado lo acompaña.
    assert!(
        edit(
            &mut p,
            EditCommand::MoveEquipment {
                equipment_id: id("tk-101"),
                to: pos(1000.0, 0.0)
            }
        )
        .is_ok()
    );
    assert_eq!(
        frame_of(&p, "eh-101").map(|f| f.0),
        Some(pos(1100.0, 350.0))
    );
}

#[test]
fn batch_applies_in_order_and_undoes_as_one() {
    let mut p = plant();
    let commands = vec![
        EditCommand::SetFrame {
            equipment_id: id("tk-101"),
            position: pos(0.0, 10.0),
            size: size(400.0, 500.0),
        },
        EditCommand::SetFrame {
            equipment_id: id("tk-102"),
            position: pos(500.0, 10.0),
            size: size(400.0, 500.0),
        },
        EditCommand::SetPipeStyle {
            connection_id: id("l-1"),
            style: PipeStyle {
                width_mm: 30.0,
                ..PipeStyle::default()
            },
        },
    ];
    let event = edit(
        &mut p,
        EditCommand::Batch {
            label: "Alinear arriba".into(),
            commands,
        },
    );
    assert!(matches!(
        event.map(|e| e.kind),
        Ok(EventKind::Grouped { count: 3, .. })
    ));
    assert_eq!(frame_of(&p, "tk-102").map(|f| f.0), Some(pos(500.0, 10.0)));
    assert_eq!(
        p.project.connections.first().map(|c| c.style.width_mm),
        Some(30.0)
    );
    undo(&mut p);
    assert_eq!(frame_of(&p, "tk-101").map(|f| f.0), Some(pos(0.0, 0.0)));
    assert_eq!(
        p.project.connections.first().map(|c| c.style.width_mm),
        Some(0.0)
    );
    // Si un cambio del lote falla, no se aplica ninguno.
    let commands = vec![
        EditCommand::SetFrame {
            equipment_id: id("tk-101"),
            position: pos(9.0, 9.0),
            size: size(400.0, 500.0),
        },
        EditCommand::Rename {
            equipment_id: id("nada"),
            tag: "X".into(),
        },
    ];
    assert!(
        edit(
            &mut p,
            EditCommand::Batch {
                label: "x".into(),
                commands
            }
        )
        .is_err()
    );
    assert_eq!(frame_of(&p, "tk-101").map(|f| f.0), Some(pos(0.0, 0.0)));
    assert_eq!(
        edit(
            &mut p,
            EditCommand::Batch {
                label: "x".into(),
                commands: vec![]
            }
        )
        .err(),
        Some(CommandError::EmptyBatch)
    );
}
