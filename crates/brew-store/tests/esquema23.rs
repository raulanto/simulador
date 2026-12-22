//! Esquema 23: un archivo de la versión 22 abre sin manufactura y con «Mantenimiento y turnos»
//! para quien editaba reglas; la plantilla HERMS trae fallas, planes y un turno válidos.

use brew_core::Permission;

#[test]
fn version_22_opens_and_rule_editors_can_maintain() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v22.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 22"));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(p.manufacturing.is_empty());
    let supervisor = p.roles.iter().find(|r| r.allows(Permission::EditRules));
    assert!(supervisor.is_some_and(|r| r.allows(Permission::Maintenance)));
}

#[test]
fn herms_template_manufacturing_reads_cleanly() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let Ok(p) = brew_store::load(dir.join("../../projects/plantilla-herms.brew.json")) else {
        panic!("no abre")
    };
    let m = &p.manufacturing;
    assert_eq!(
        brew_core::manufacturing::problems(&p, m),
        Vec::<String>::new()
    );
    // P-101, P-102, EH-101 y la llenadora FL-401 (esquema 24).
    assert_eq!(m.failures.len(), 4);
    assert_eq!(m.plans.len(), 2);
    assert!(m.calendar_of_role("Cervecero").is_some());
    assert_eq!(
        brew_core::cost::problems(&p, &p.costs),
        Vec::<String>::new()
    );
}
