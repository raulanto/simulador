use super::*;
use crate::Workspace;

fn revs(ws: &Workspace, id: &str) -> BTreeMap<String, i64> {
    let mut q = ws
        .conn
        .prepare("SELECT part, rev FROM project_parts WHERE project_id = ?1")
        .unwrap_or_else(|e| panic!("{e}"));
    q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap_or_else(|e| panic!("{e}"))
        .collect::<Result<_, _>>()
        .unwrap_or_else(|e| panic!("{e}"))
}

fn first(ws: &Workspace) -> String {
    ws.projects(false).unwrap_or_default()[0].id.clone()
}

/// Base temporal propia de la prueba.
fn temp_db(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("brew-parts-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir.join("workspace.db")
}

#[test]
fn cambiar_solo_costos_reescribe_solo_esa_parte() -> Result<(), DbError> {
    let mut ws = Workspace::in_memory()?;
    let id = first(&ws);
    let before = revs(&ws, &id);
    assert_eq!(before.len(), brew_store::package::PARTS.len() + 1);
    let mut p = ws.load(&id)?;
    ws.save(&id, &p)?;
    assert_eq!(
        revs(&ws, &id),
        before,
        "guardar sin cambios no escribe nada"
    );
    p.costs.currency.code = "USD".into();
    ws.save(&id, &p)?;
    let after = revs(&ws, &id);
    let changed: Vec<&String> = after.keys().filter(|k| after[*k] != before[*k]).collect();
    assert_eq!(changed, ["costos.json"]);
    assert_eq!(ws.load(&id)?, p);
    Ok(())
}

#[test]
fn una_falla_a_media_escritura_no_deja_el_proyecto_a_medias() -> Result<(), DbError> {
    let mut ws = Workspace::in_memory()?;
    let id = first(&ws);
    let original = ws.load(&id)?;
    ws.conn.execute_batch(
        "CREATE TEMP TRIGGER falla BEFORE UPDATE ON main.project_parts
         WHEN NEW.part = 'logistica.json'
         BEGIN SELECT RAISE(ABORT, 'falla a media escritura'); END;",
    )?;
    let mut p = original.clone();
    p.costs.currency.code = "USD".into();
    p.transport.nodes.clear();
    assert!(ws.save(&id, &p).is_err());
    assert_eq!(ws.load(&id)?, original, "ni costos se guardó");
    Ok(())
}

#[test]
fn los_modulos_apagados_conservan_sus_datos() -> Result<(), DbError> {
    let mut ws = Workspace::in_memory()?;
    let id = first(&ws);
    let mut p = ws.load(&id)?;
    p.modules = Some(brew_core::modules::Preset::Basic.modules());
    ws.save(&id, &p)?;
    let back = ws.load(&id)?;
    assert!(!back.transport.nodes.is_empty());
    assert_eq!(back, p);
    Ok(())
}

#[test]
fn una_base_vieja_con_varios_proyectos_migra_identica_y_una_sola_vez() -> Result<(), DbError> {
    let path = temp_db("vieja");
    let mut originals = Vec::new();
    {
        let ws = Workspace::open(&path)?;
        for t in ["agua", "vacio", "banco"] {
            let tid = ws
                .templates()?
                .into_iter()
                .find(|r| r.id.contains(t))
                .map(|r| r.id);
            ws.create_from_template(&tid.unwrap_or_default(), t)?;
        }
        // Como estaba en la versión 6: el documento en su columna y sin partes.
        for row in ws.projects(true)? {
            let p = ws.load(&row.id)?;
            ws.conn.execute(
                "UPDATE projects SET document = ?2 WHERE id = ?1",
                params![row.id, brew_store::to_string(&p)?],
            )?;
            originals.push((row.id, p));
        }
        ws.conn
            .execute_batch("DROP TABLE project_parts; PRAGMA user_version = 6;")?;
    }
    assert_eq!(originals.len(), 4);
    let ws = Workspace::open(&path)?;
    let copy = ws.backup.clone().unwrap_or_default();
    assert!(copy.is_file(), "respaldo {}", copy.display());
    assert!(
        copy.file_name()
            .is_some_and(|n| n.to_string_lossy().contains("respaldo-v6"))
    );
    for (id, p) in &originals {
        assert_eq!(&ws.load(id)?, p);
        let kept: String =
            ws.conn
                .query_row("SELECT document FROM projects WHERE id = ?1", [id], |r| {
                    r.get(0)
                })?;
        assert!(!kept.is_empty(), "el documento viejo se conserva");
    }
    let revs_before = revs(&ws, &originals[0].0);
    drop(ws);
    let ws = Workspace::open(&path)?;
    assert!(ws.backup.is_none(), "ya migrada: ni respaldo ni migración");
    assert_eq!(revs(&ws, &originals[0].0), revs_before);
    Ok(())
}

#[test]
fn una_migracion_que_falla_revierte_todo() -> Result<(), DbError> {
    let path = temp_db("revierte");
    {
        let ws = Workspace::open(&path)?;
        let id = first(&ws);
        let p = ws.load(&id)?;
        ws.conn.execute(
            "UPDATE projects SET document = ?2 WHERE id = ?1",
            params![id, brew_store::to_string(&p)?],
        )?;
        ws.conn.execute_batch(
            "DROP TABLE project_parts; PRAGMA user_version = 6;
             CREATE TABLE project_parts (x INTEGER);",
        )?;
    }
    // La tabla ya existe con otra forma: la migración falla y la base queda en 6.
    assert!(Workspace::open(&path).is_err());
    let conn = Connection::open(&path)?;
    let v: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    assert_eq!(v, 6);
    Ok(())
}

#[test]
fn ida_y_vuelta_con_brew_json_y_brewproj() -> Result<(), DbError> {
    let ws = Workspace::in_memory()?;
    let dir = temp_db("ida").with_file_name("");
    let old = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../brew-store/tests/fixtures/plantilla-v20.brew.json");
    let id = ws.import(&old)?;
    let p = ws.load(&id)?;
    ws.export(&id, dir.join("x.brew.json"))?;
    assert_eq!(brew_store::load(dir.join("x.brew.json"))?, p);
    let pkg = dir.join("x.brewproj");
    brew_store::package::export(&p, &pkg, &id)?;
    assert_eq!(brew_store::package::import(&pkg)?, p);
    Ok(())
}

#[test]
fn importar_un_paquete_crea_otro_proyecto_y_no_sobrescribe() -> Result<(), DbError> {
    let ws = Workspace::in_memory()?;
    let id = first(&ws);
    let p = ws.load(&id)?;
    let pkg = temp_db("importar").with_file_name("Mismo.brewproj");
    brew_store::package::export(&p, &pkg, &id)?;
    let a = ws.import_package(&pkg)?;
    let b = ws.import_package(&pkg)?;
    assert!(a != id && b != id && a != b, "{id} {a} {b}");
    assert_eq!(ws.load(&a)?, p);
    assert_eq!(ws.load(&id)?, p, "el original no cambia");
    std::fs::remove_file(pkg.join("costos.json")).map_err(brew_store::StoreError::from)?;
    let why = ws
        .import_package(&pkg)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(why.contains("falta costos.json"), "{why}");
    Ok(())
}
