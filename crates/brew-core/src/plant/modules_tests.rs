//! Módulos en la planta (ADR 0016): apagar no borra datos y deja de simular; encender sin
//! dependencias se rechaza; el cambio deja evento y se deshace.

use jiff::Timestamp;

use super::Plant;
use crate::command::{Command, EditCommand};
use crate::modules::{self, ModuleId, Preset};
use crate::transport::TransportCommand;

const T0: Timestamp = Timestamp::UNIX_EPOCH;

fn exec(p: &mut Plant, c: Command) -> Result<(), String> {
    p.execute(c, crate::test_support::user("supervisor"), T0)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn set(p: &mut Plant, modules: modules::ModuleSet) -> Result<(), String> {
    exec(p, Command::Edit(EditCommand::SetModules { modules }))
}

fn run(p: &mut Plant, seconds: u32) {
    for _ in 0..seconds {
        p.tick(1.0, Default::default(), T0);
    }
}

fn plant() -> Plant {
    let mut t = crate::transport::tests::network();
    t.vehicles = vec![super::transport_tests::forklift("MC-1", "muelle")];
    let mut p = crate::test_support::project();
    p.transport = t;
    Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn apagar_conserva_los_datos_y_deja_de_simular() {
    let mut p = plant();
    let before = p.project.transport.clone();
    let c = Command::Transport(TransportCommand::Trip {
        from: crate::id::ElementId::new("muelle"),
        to: crate::id::ElementId::new("almacen"),
        what: "tarima".into(),
    });
    if let Err(e) = exec(&mut p, c) {
        panic!("{e}")
    }
    if let Err(e) = set(&mut p, Preset::Basic.modules()) {
        panic!("{e}")
    }
    assert!(!p.project.module_on(ModuleId::Transport));
    assert_eq!(p.project.transport, before, "apagar no borra la red");
    run(&mut p, 100);
    assert_eq!(p.transport().delivered, 0, "apagado no se mueve");
    let back = modules::enable(&Preset::Basic.modules(), ModuleId::Transport);
    if let Err(e) = set(&mut p, back) {
        panic!("{e}")
    }
    assert_eq!(p.project.transport, before);
    run(&mut p, 50);
    assert_eq!(
        p.transport().delivered,
        1,
        "encendido otra vez, el viaje sigue"
    );
}

#[test]
fn sin_dependencias_se_rechaza_y_el_cambio_se_deshace() {
    let mut p = plant();
    let mut bad = Preset::Basic.modules();
    bad.insert(ModuleId::Packaging);
    let Err(why) = set(&mut p, bad) else {
        panic!("se aceptó envasado sin materiales")
    };
    assert!(why.contains("necesita"), "{why}");
    assert_eq!(p.project.modules, None);
    if let Err(e) = set(&mut p, Preset::Services.modules()) {
        panic!("{e}")
    }
    assert!(p.log().all().iter().any(|e| matches!(
        &e.kind,
        crate::event::EventKind::ModulesChanged { label } if label.contains("apagados")
    )));
    if let Err(e) = exec(&mut p, Command::Undo) {
        panic!("{e}")
    }
    assert_eq!(p.project.modules, None, "deshacer vuelve a todos");
}
