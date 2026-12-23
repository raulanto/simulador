//! Permisos en el dominio y solicitudes de autorización.

use jiff::Timestamp;

use super::Plant;
use crate::auth::{AuthCommand, Permission};
use crate::command::{Command, CommandError};
use crate::equipment::EquipmentState;
use crate::event::{AccessEvent, EventKind};
use crate::id::ElementId;
use crate::stage::Stage;
use crate::test_support::{store_project, user};

fn plant() -> Plant {
    let mut project = store_project();
    if let Some(e) = project.equipment_mut(&ElementId::new("tk-101")) {
        e.requires_authorization = true;
    }
    Plant::new(project, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

fn run(p: &mut Plant, c: Command, who: &str) -> Result<EventKind, CommandError> {
    p.execute(c, user(who), Timestamp::UNIX_EPOCH)
        .map(|e| e.kind.clone())
}

fn state(p: &Plant) -> Option<EquipmentState> {
    p.project
        .equipment(&ElementId::new("tk-101"))
        .map(|e| e.state)
}

#[test]
fn operator_is_denied_and_the_rejection_is_logged() {
    let mut p = plant();
    let force = Command::ForceStage {
        stage: Stage::E2Mashing,
    };
    let denied = run(&mut p, force.clone(), "operador");
    assert!(matches!(
        denied,
        Err(CommandError::Denied {
            permission: "Forzar etapa",
            ..
        })
    ));
    assert!(matches!(
        p.log().all().last().map(|e| &e.kind),
        Some(EventKind::CommandRejected { .. })
    ));
    assert!(run(&mut p, force, "supervisor").is_ok());
    assert_eq!(p.stage, Stage::E2Mashing);
    assert_eq!(
        run(&mut p, Command::EmergencyStop, "nadie"),
        Err(CommandError::UnknownUser("nadie".into()))
    );
}

#[test]
fn critical_equipment_waits_for_a_supervisor() {
    let mut p = plant();
    let on = Command::TurnOn {
        equipment_id: ElementId::new("tk-101"),
    };
    let asked = run(&mut p, on, "operador");
    assert!(matches!(
        asked,
        Ok(EventKind::Access(
            AccessEvent::AuthorizationRequested { .. }
        ))
    ));
    assert_eq!(state(&p), Some(EquipmentState::Pending));
    let request = p.requests()[0].id.clone();
    let resolve = |approve| {
        Command::Auth(AuthCommand::Resolve {
            request_id: request.clone(),
            approve,
        })
    };
    assert!(matches!(
        run(&mut p, resolve(true), "operador"),
        Err(CommandError::Denied { .. })
    ));
    assert!(run(&mut p, resolve(true), "supervisor").is_ok());
    assert_eq!(state(&p), Some(EquipmentState::On));
    assert!(p.requests().is_empty());
    // El supervisor enciende sin pedir.
    assert!(
        run(
            &mut p,
            Command::TurnOff {
                equipment_id: ElementId::new("tk-101")
            },
            "supervisor"
        )
        .is_ok()
    );
    assert!(
        run(
            &mut p,
            Command::TurnOn {
                equipment_id: ElementId::new("tk-101")
            },
            "supervisor"
        )
        .is_ok()
    );
    assert_eq!(state(&p), Some(EquipmentState::On));
}

#[test]
fn a_rejected_request_leaves_the_equipment_off() {
    let mut p = plant();
    assert!(
        run(
            &mut p,
            Command::TurnOn {
                equipment_id: ElementId::new("tk-101")
            },
            "operador"
        )
        .is_ok()
    );
    let request = p.requests()[0].id.clone();
    assert!(
        run(
            &mut p,
            Command::Auth(AuthCommand::Resolve {
                request_id: request,
                approve: false
            }),
            "supervisor"
        )
        .is_ok()
    );
    assert_eq!(state(&p), Some(EquipmentState::Off));
}

#[test]
fn roles_are_configurable_but_someone_keeps_user_management() {
    let mut p = plant();
    let grant = |allowed| {
        Command::Auth(AuthCommand::SetPermission {
            role: ElementId::new("operador"),
            permission: Permission::ForceStage,
            allowed,
        })
    };
    assert!(run(&mut p, grant(true), "admin").is_ok());
    assert!(
        run(
            &mut p,
            Command::ForceStage {
                stage: Stage::E1WaterHeating
            },
            "operador"
        )
        .is_ok()
    );
    let strip = Command::Auth(AuthCommand::SetPermission {
        role: ElementId::new("administrador"),
        permission: Permission::ManageUsers,
        allowed: false,
    });
    assert_eq!(run(&mut p, strip, "admin"), Err(CommandError::LastAdmin));
    assert!(p.can(&user("admin"), Permission::ManageUsers));
}

#[test]
fn some_role_keeps_module_management() {
    let mut p = plant();
    let strip = Command::Auth(AuthCommand::SetPermission {
        role: ElementId::new("administrador"),
        permission: Permission::ManageModules,
        allowed: false,
    });
    let Err(CommandError::InvalidParameter(why)) = run(&mut p, strip, "admin") else {
        panic!("se quitó el último «Administrar módulos»")
    };
    assert!(why.contains("Administrar módulos"));
    assert!(p.can(&user("admin"), Permission::ManageModules));
}
