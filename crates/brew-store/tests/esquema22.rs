//! Esquema 22: un archivo de la versión 21 abre sin costos y con «Ver y editar costos» para
//! quien editaba reglas; la plantilla HERMS trae tarifas de ejemplo que se leen sin problemas.

use brew_core::Permission;

#[test]
fn version_21_opens_and_rule_editors_can_edit_costs() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v21.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 21"));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(p.costs.is_empty());
    let supervisor = p.roles.iter().find(|r| r.allows(Permission::EditRules));
    assert!(supervisor.is_some_and(|r| r.allows(Permission::EditCosts)));
}

#[test]
fn herms_template_costs_read_cleanly() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let Ok(p) = brew_store::load(dir.join("../../projects/plantilla-herms.brew.json")) else {
        panic!("no abre")
    };
    assert!(!p.costs.note.is_empty(), "avisa que son valores de ejemplo");
    assert_eq!(
        brew_core::cost::problems(&p, &p.costs),
        Vec::<String>::new()
    );
    assert_eq!(p.costs.currency.code, "MXN");
}
