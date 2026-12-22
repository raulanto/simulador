//! Tablas propias (ADR 0005): almacenes, ubicaciones, lotes con su existencia, movimientos,
//! lotes de producción, roles y usuarios de cada proyecto. Son una proyección del documento,
//! que sigue siendo la fuente de verdad (y lo que viaja en el `.brew.json`): se rehacen en la
//! misma transacción que guarda el documento. Los movimientos solo se agregan. No hay
//! contraseñas: el dominio no las tiene.

use brew_core::Project;
use rusqlite::{Transaction, params};

use crate::error::DbError;
use crate::workspace::Workspace;

const REBUILT: [&str; 6] = [
    "warehouses",
    "locations",
    "lots",
    "batches",
    "roles",
    "users",
];

fn text<T: serde::Serialize>(v: &T) -> Result<String, DbError> {
    Ok(match serde_json::to_value(v)? {
        serde_json::Value::String(s) => s,
        other => other.to_string(),
    })
}

/// Rehace las tablas del proyecto `id` desde el documento.
pub(crate) fn sync(tx: &Transaction, id: &str, p: &Project) -> Result<(), DbError> {
    for t in REBUILT {
        tx.execute(&format!("DELETE FROM {t} WHERE project_id = ?1"), [id])?;
    }
    let inv = &p.inventory;
    for w in &inv.warehouses {
        tx.execute(
            "INSERT INTO warehouses VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, w.id.0, w.code, w.name, text(&w.kind)?],
        )?;
        for l in &w.locations {
            tx.execute(
                "INSERT INTO locations VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    l.id.0,
                    w.id.0,
                    l.parent.as_ref().map(|x| x.0.clone()),
                    l.code,
                    l.name,
                    w.path(&l.id),
                    l.capacity,
                    l.min_c,
                    l.max_c
                ],
            )?;
        }
    }
    for l in &inv.lots {
        tx.execute(
            "INSERT INTO lots VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                id,
                l.id.0,
                l.material_id.0,
                l.supplier_id.0,
                l.supplier_lot,
                l.document,
                l.expires.map(|d| d.to_string()),
                text(&l.status)?,
                inv.location_of(&l.id).map(|x| x.0),
                inv.on_hand(&l.id),
                inv.available(&l.id),
                l.received_by.0,
                text(&l.received_at)?
            ],
        )?;
    }
    for m in inv.movements() {
        tx.execute(
            "INSERT OR IGNORE INTO movements VALUES
             (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                id,
                m.seq as i64,
                text(&m.kind)?,
                m.lot_id.0,
                m.quantity,
                m.batch_id.as_ref().map(|b| b.0.clone()),
                m.stage.map(|s| s.0),
                m.to.as_ref().map(|t| t.0.clone()),
                m.reason,
                m.user.0,
                text(&m.wall_time)?,
                m.sim_time_s
            ],
        )?;
    }
    for b in &p.batches {
        tx.execute(
            "INSERT INTO batches VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                b.id.0,
                b.code,
                b.recipe_id.0,
                text(&b.status)?,
                b.created_by.0,
                text(&b.created_at)?
            ],
        )?;
    }
    for r in &p.roles {
        tx.execute(
            "INSERT INTO roles VALUES (?1, ?2, ?3, ?4)",
            params![id, r.id.0, r.name, serde_json::to_string(&r.permissions)?],
        )?;
    }
    for u in &p.users {
        tx.execute(
            "INSERT INTO users VALUES (?1, ?2, ?3, ?4)",
            params![id, u.id.0, u.name, u.role.0],
        )?;
    }
    Ok(())
}

/// Borra lo del proyecto en las tablas propias (el proyecto ya no debe estar).
pub(crate) fn drop_project(tx: &Transaction, id: &str) -> Result<(), DbError> {
    for t in REBUILT.iter().chain(&["movements"]) {
        tx.execute(&format!("DELETE FROM {t} WHERE project_id = ?1"), [id])?;
    }
    crate::history::drop_project(tx, id)
}

/// Un lote como queda en su tabla.
#[derive(Debug, Clone, PartialEq)]
pub struct LotRow {
    pub id: String,
    pub material_id: String,
    pub status: String,
    pub location_id: Option<String>,
    pub on_hand: f64,
}

impl Workspace {
    /// Lotes del proyecto desde su tabla, en orden de id.
    pub fn lot_rows(&self, project_id: &str) -> Result<Vec<LotRow>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT id, material_id, status, location_id, on_hand FROM lots
             WHERE project_id = ?1 ORDER BY id",
        )?;
        let rows = q.query_map([project_id], |r| {
            Ok(LotRow {
                id: r.get(0)?,
                material_id: r.get(1)?,
                status: r.get(2)?,
                location_id: r.get(3)?,
                on_hand: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Cuántas filas tiene el proyecto en una tabla propia.
    pub fn table_count(&self, table: &str, project_id: &str) -> Result<i64, DbError> {
        if !REBUILT.contains(&table) && table != "movements" {
            return Err(DbError::Invalid(format!("no hay tabla {table}")));
        }
        Ok(self.conn.query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE project_id = ?1"),
            [project_id],
            |r| r.get(0),
        )?)
    }

    /// Rehace las tablas de todos los proyectos (al pasar una base vieja a la versión 3).
    pub(crate) fn resync_all(&mut self) -> Result<(), DbError> {
        let ids: Vec<String> = self.projects(true)?.into_iter().map(|r| r.id).collect();
        for id in ids {
            let p = self.load(&id)?;
            let tx = self.conn.transaction()?;
            sync(&tx, &id, &p)?;
            tx.commit()?;
        }
        Ok(())
    }
}
