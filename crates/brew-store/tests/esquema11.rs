//! Esquema 11: los interbloqueos de la versión 10 reciben id y los roles que editan reglas, los
//! permisos de alarmas y de bypass, sin perder nada más.

use brew_core::auth::Permission;

#[test]
fn version_10_interlocks_get_ids_and_supervisors_the_new_permissions() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::fs::read_to_string(dir.join("tests/fixtures/plantilla-v10.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 10"));
    let old: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let p = brew_store::from_str(&json);
    assert!(p.is_ok(), "{p:?}");
    let Ok(p) = p else { return };
    let olds = old["interlocks"].as_array().cloned().unwrap_or_default();
    assert_eq!(p.interlocks.len(), olds.len());
    for (n, (il, o)) in p.interlocks.iter().zip(&olds).enumerate() {
        assert_eq!(il.id.0, format!("il-{:03}", n + 1));
        assert_eq!(
            il.description,
            o["description"].as_str().unwrap_or_default()
        );
        assert_eq!(
            il.conditions.len(),
            o["conditions"].as_array().map_or(0, Vec::len)
        );
    }
    let role = |id: &str| p.roles.iter().find(|r| r.id.0 == id);
    assert!(role("supervisor").is_some_and(|r| r.allows(Permission::EditAlarms)));
    assert!(role("administrador").is_some_and(|r| r.allows(Permission::BypassInterlocks)));
    assert!(role("operador").is_some_and(|r| !r.allows(Permission::EditAlarms)));
    assert_eq!(
        p.sensors.len(),
        old["sensors"].as_array().map_or(0, Vec::len)
    );
    assert!(
        p.sensors
            .iter()
            .all(|s| s.pipe.is_none() && s.calibration.is_none())
    );
}
