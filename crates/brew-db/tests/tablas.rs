//! Tablas propias (ADR 0005): almacenes, ubicaciones, lotes, movimientos, lotes de producción,
//! roles y usuarios se llenan al guardar, siguen al documento y los movimientos no se editan.

use brew_core::{Command, InventoryCommand, Plant, UserId};
use brew_db::{DbError, Workspace};
use jiff::Timestamp;

#[test]
fn tables_follow_the_document() -> Result<(), DbError> {
    let mut ws = Workspace::in_memory()?;
    let id = ws.projects(false)?[0].id.clone();
    let p = ws.load(&id)?;
    assert_eq!(
        ws.table_count("warehouses", &id)?,
        p.inventory.warehouses.len() as i64
    );
    assert_eq!(ws.table_count("roles", &id)?, p.roles.len() as i64);
    assert_eq!(ws.table_count("users", &id)?, p.users.len() as i64);
    let lots_before = ws.lot_rows(&id)?.len();
    let moves_before = ws.table_count("movements", &id)?;
    let mut plant =
        Plant::new(p, Timestamp::UNIX_EPOCH).map_err(|e| DbError::Invalid(e.to_string()))?;
    let material = plant.project.inventory.materials[0].id.clone();
    let supplier = plant.project.inventory.suppliers[0].id.clone();
    let admin = plant
        .project
        .users
        .last()
        .map(|u| u.id.clone())
        .unwrap_or(UserId("admin".into()));
    plant
        .execute(
            Command::Inventory(InventoryCommand::Receive {
                material_id: material.clone(),
                supplier_id: supplier,
                document: "F-77".into(),
                supplier_lot: "X-1".into(),
                quantity: 2.0,
                expires: None,
                location: String::new(),
                order: None,
                unit_cost: None,
            }),
            admin,
            Timestamp::UNIX_EPOCH,
        )
        .map_err(|e| DbError::Invalid(e.to_string()))?;
    ws.save(&id, &plant.project)?;
    let lots = ws.lot_rows(&id)?;
    assert_eq!(lots.len(), lots_before + 1);
    let new = lots
        .iter()
        .find(|l| l.material_id == material.0 && l.on_hand == 2.0);
    assert!(new.is_some_and(|l| l.location_id.is_some()), "{lots:?}");
    assert_eq!(ws.table_count("movements", &id)?, moves_before + 1);
    // Guardar otra vez no repite movimientos.
    ws.save(&id, &plant.project)?;
    assert_eq!(ws.table_count("movements", &id)?, moves_before + 1);
    Ok(())
}

#[test]
fn an_old_base_gets_its_tables_and_movements_cannot_change() -> Result<(), DbError> {
    let path = std::env::temp_dir().join(format!("brew-tablas-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let (id, doc) = {
        let ws = Workspace::open(&path)?;
        let id = ws.projects(false)?[0].id.clone();
        let doc = brew_store::to_string(&ws.load(&id)?)?;
        (id, doc)
    };
    {
        // Como una base de la versión 2: sin filas en las tablas propias.
        let conn = rusqlite::Connection::open(&path)?;
        conn.execute("DELETE FROM users", [])?;
        // Antes de la versión 7 el proyecto vivía entero en `projects.document`.
        conn.execute("UPDATE projects SET document = ?1", [&doc])?;
        conn.pragma_update(None, "user_version", 2)?;
        conn.execute_batch(
            "DROP TABLE warehouses; DROP TABLE locations; DROP TABLE lots; DROP TABLE movements;
             DROP TABLE batches; DROP TABLE roles; DROP TABLE users; DROP TABLE ui_state;
             DROP TABLE runs; DROP TABLE samples; DROP TABLE samples_minute;
             DROP TABLE samples_hour; DROP TABLE state_changes; DROP TABLE run_events;
             DROP TABLE experiment_runs; DROP TABLE project_parts;",
        )?;
    }
    let ws = Workspace::open(&path)?;
    let p = ws.load(&id)?;
    assert_eq!(ws.table_count("users", &id)?, p.users.len() as i64);
    assert_eq!(
        ws.table_count("locations", &id)?,
        p.inventory.locations().count() as i64
    );
    drop(ws);
    let conn = rusqlite::Connection::open(&path)?;
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM movements", [], |r| r.get(0))?;
    if n > 0 {
        assert!(
            conn.execute("UPDATE movements SET quantity = 0", [])
                .is_err()
        );
        assert!(conn.execute("DELETE FROM movements", []).is_err());
    }
    drop(conn);
    let _ = std::fs::remove_file(&path);
    Ok(())
}
