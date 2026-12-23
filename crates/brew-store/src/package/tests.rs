use std::collections::BTreeMap;
use std::path::PathBuf;

use super::*;

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn herms() -> Project {
    crate::load(repo("../../projects/plantilla-herms.brew.json")).unwrap_or_else(|e| panic!("{e}"))
}

/// Carpeta temporal propia de la prueba, vacía.
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("brewproj-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap_or_else(|e| panic!("{e}"));
    d
}

#[test]
fn todo_campo_tiene_parte_y_unir_da_el_mismo_documento() {
    for p in [herms(), Project::new("vacío")] {
        let doc = serde_json::to_value(&p).unwrap_or_else(|e| panic!("{e}"));
        let (manifest, files) = split(&doc).unwrap_or_else(|e| panic!("{e}"));
        let files: BTreeMap<String, Value> =
            files.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        assert_eq!(join(&manifest, &files).ok(), Some(doc));
    }
    // Un campo nuevo sin parte se nota al exportar, no se pierde.
    let mut doc = serde_json::to_value(herms()).unwrap_or_default();
    doc["campo_nuevo"] = Value::from(1);
    assert!(split(&doc).is_err());
}

#[test]
fn ida_y_vuelta_desde_un_archivo_viejo() {
    let old = crate::load(repo("tests/fixtures/plantilla-v20.brew.json"))
        .unwrap_or_else(|e| panic!("{e}"));
    let dir = scratch("ida").join("Viejo.brewproj");
    export(&old, &dir, "p-1").unwrap_or_else(|e| panic!("{e}"));
    assert!(dir.join("manifest.json").is_file() && dir.join("assets").is_dir());
    assert_eq!(import(&dir).ok(), Some(old.clone()));
    // Exportar otra vez da los mismos bytes y conserva lo que haya en assets/.
    let before = fs::read_to_string(dir.join("plano.json")).unwrap_or_default();
    fs::write(dir.join("assets/logo.svg"), "<svg/>").unwrap_or_else(|e| panic!("{e}"));
    export(&old, &dir, "p-1").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        fs::read_to_string(dir.join("plano.json")).unwrap_or_default(),
        before
    );
    assert!(dir.join("assets/logo.svg").is_file());
}

#[test]
fn los_datos_de_modulos_apagados_viajan() {
    let mut p = herms();
    p.modules = Some(brew_core::modules::Preset::Basic.modules());
    let dir = scratch("apagados").join("Apagados.brewproj");
    export(&p, &dir, "p-2").unwrap_or_else(|e| panic!("{e}"));
    let back = import(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(!back.module_on(brew_core::modules::ModuleId::Transport));
    assert_eq!(back.transport, p.transport);
    assert_eq!(back, p);
}

#[test]
fn un_paquete_incompleto_o_danado_se_rechaza_con_motivo() {
    let base = scratch("danado");
    let dir = base.join("Roto.brewproj");
    export(&herms(), &dir, "p-3").unwrap_or_else(|e| panic!("{e}"));
    fs::remove_file(dir.join("costos.json")).unwrap_or_else(|e| panic!("{e}"));
    let why = |d: &Path| import(d).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(why(&dir).contains("falta costos.json"), "{}", why(&dir));
    fs::write(dir.join("costos.json"), "{ no es json").unwrap_or_else(|e| panic!("{e}"));
    assert!(why(&dir).contains("costos.json dañado"), "{}", why(&dir));
    fs::write(dir.join("costos.json"), r#"{"equipment": []}"#).unwrap_or_else(|e| panic!("{e}"));
    assert!(why(&dir).contains("no es suyo"), "{}", why(&dir));
    assert!(why(&base).contains("falta manifest.json"), "{}", why(&base));
}

#[test]
fn nunca_borra_una_carpeta_que_no_es_paquete() {
    let dir = scratch("ajena").join("Mio.brewproj");
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    fs::write(dir.join("notas.txt"), "mío").unwrap_or_else(|e| panic!("{e}"));
    let err = export(&herms(), &dir, "p-4").err().map(|e| e.to_string());
    assert!(err.is_some_and(|e| e.contains("no se toca")));
    assert!(dir.join("notas.txt").is_file());
    assert!(!dir.join("manifest.json").exists());
    let wrong = dir.with_extension("zip");
    assert!(export(&herms(), &wrong, "p-4").is_err());
}
