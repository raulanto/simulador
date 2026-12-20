//! Catálogo de componentes del proyecto: un tipo nuevo se agrega, se usa en el plano, no se
//! borra mientras se use y todo se deshace.

use super::*;
use crate::catalog::ComponentType;
use crate::command::EditCommand;
use crate::equipment::EquipmentKind;
use crate::test_support::project;
use crate::units::{PositionMm, SizeMm};

fn chlorination() -> ComponentType {
    ComponentType {
        design: Default::default(),
        id: ElementId::new("tipo-cloracion"),
        name: "Tanque de cloración".into(),
        category: "Tratamiento".into(),
        model: EquipmentKind::Tank,
        prefix: "TC".into(),
        size: SizeMm {
            width: 600.0,
            height: 900.0,
        },
        power_w: None,
        inputs: vec!["in".into()],
        outputs: vec!["out".into()],
    }
}

fn edit(p: &mut Plant, c: EditCommand) -> Result<(), CommandError> {
    p.execute(
        Command::Edit(c),
        UserId("ana".into()),
        Timestamp::UNIX_EPOCH,
    )
    .map(|_| ())
}

#[test]
fn custom_type_is_placed_kept_while_used_and_undone() {
    let mut p = Plant::new(project(), Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let ty = chlorination();
    assert_eq!(
        edit(
            &mut p,
            EditCommand::SetComponentType {
                component: Box::new(ty.clone())
            }
        ),
        Ok(())
    );
    let at = PositionMm { x: 0.0, y: 0.0 };
    assert_eq!(
        edit(
            &mut p,
            EditCommand::AddEquipment {
                component_id: ty.id.clone(),
                position: at
            }
        ),
        Ok(())
    );
    let placed = p.project.equipment(&ElementId::new("tc-101")).cloned();
    assert_eq!(
        placed.as_ref().map(|e| (e.kind, e.ports.len())),
        Some((EquipmentKind::Tank, 2))
    );
    let remove = EditCommand::RemoveComponentType {
        component_id: ty.id.clone(),
    };
    assert!(edit(&mut p, remove.clone()).is_err(), "se usa en el plano");
    // Su modelo no cambia mientras esté en el plano; el nombre sí.
    let mut pump = ty.clone();
    pump.model = EquipmentKind::Pump;
    assert!(
        edit(
            &mut p,
            EditCommand::SetComponentType {
                component: Box::new(pump)
            }
        )
        .is_err()
    );
    let mut bad = ty.clone();
    bad.id = ElementId::new("otro");
    assert!(
        edit(
            &mut p,
            EditCommand::SetComponentType {
                component: Box::new(bad)
            }
        )
        .is_err(),
        "prefijo repetido"
    );
    assert_eq!(
        p.execute(Command::Undo, UserId("ana".into()), Timestamp::UNIX_EPOCH)
            .map(|_| ()),
        Ok(())
    );
    assert_eq!(edit(&mut p, remove), Ok(()));
    assert!(p.project.component(&ty.id).is_none());
    assert_eq!(
        p.execute(Command::Undo, UserId("ana".into()), Timestamp::UNIX_EPOCH)
            .map(|_| ()),
        Ok(())
    );
    assert_eq!(p.project.component(&ty.id), Some(&ty));
}

#[test]
fn project_info_is_validated_logged_and_undone() {
    let mut p = Plant::new(project(), Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let mut s = p.project.settings.clone();
    s.plan.grid_mm = 0.0;
    let bad = EditCommand::SetProjectInfo {
        name: "Otra".into(),
        settings: Box::new(s.clone()),
    };
    assert!(edit(&mut p, bad).is_err());
    s.plan.grid_mm = 25.0;
    let good = EditCommand::SetProjectInfo {
        name: "Otra".into(),
        settings: Box::new(s),
    };
    assert_eq!(edit(&mut p, good), Ok(()));
    assert_eq!((p.project.name.as_str(), p.grid().step_mm), ("Otra", 25.0));
    assert_eq!(
        p.execute(Command::Undo, UserId("ana".into()), Timestamp::UNIX_EPOCH)
            .map(|_| ()),
        Ok(())
    );
    assert_eq!(p.grid().step_mm, 50.0);
}
