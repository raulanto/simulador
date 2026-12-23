//! Esquema 29 (ADR 0016): un archivo de la versión 28 abre con los módulos que usa y quien
//! gestionaba usuarios puede administrar módulos; las plantillas declaran sus módulos.

use brew_core::modules::{self, ModuleId};
use brew_core::{Permission, Project};

fn dir() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn open(path: &str) -> Project {
    let json = std::fs::read_to_string(dir().join(path)).unwrap_or_default();
    brew_store::from_str(&json).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn version_28_detects_its_modules() {
    let p = open("tests/fixtures/plantilla-v28.brew.json");
    let Some(m) = &p.modules else {
        panic!("sin módulos detectados")
    };
    for on in [
        ModuleId::Transport,
        ModuleId::Packaging,
        ModuleId::Costs,
        ModuleId::Sensors,
    ] {
        assert!(m.contains(&on), "{on:?}");
    }
    assert!(
        !m.contains(&ModuleId::Experiments),
        "HERMS v28 no tenía experimentos"
    );
    assert!(modules::problems(m).is_empty());
    assert!(
        p.roles
            .iter()
            .filter(|r| r.allows(Permission::ManageUsers))
            .all(|r| r.allows(Permission::ManageModules))
    );
    // Ida y vuelta: lo guardado vuelve igual, con sus módulos.
    let Ok(json) = brew_store::to_string(&p) else {
        panic!("no guarda")
    };
    assert_eq!(brew_store::from_str(&json).ok(), Some(p));
}

#[test]
fn templates_declare_their_modules() {
    for n in ["vacia", "herms", "agua", "banco", "urgencias"] {
        let p = open(&format!("../../projects/plantilla-{n}.brew.json"));
        let Some(m) = &p.modules else {
            panic!("{n} sin módulos")
        };
        assert!(
            modules::problems(m).is_empty(),
            "{n}: {:?}",
            modules::problems(m)
        );
        // Lo que la plantilla usa está encendido.
        assert!(
            modules::detect(&p)
                .iter()
                .all(|d| m.contains(d) || *d == ModuleId::History),
            "{n}"
        );
    }
}
