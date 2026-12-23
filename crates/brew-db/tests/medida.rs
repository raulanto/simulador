//! Medida a mano del guardado y la apertura de HERMS (ADR 0017):
//! `cargo test -p brew-db --release --test medida -- --ignored --nocapture`.

use std::time::Instant;

use brew_db::{DbError, Workspace};
use rusqlite::params;

#[test]
#[ignore]
fn guardar_y_abrir_herms() -> Result<(), DbError> {
    let path = std::env::temp_dir().join(format!("brew-medida-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut ws = Workspace::open(&path)?;
    let id = ws.projects(false)?[0].id.clone();
    let mut p = ws.load(&id)?;
    let n = 200;
    let time = |label: &str, f: &mut dyn FnMut() -> Result<(), DbError>| -> Result<(), DbError> {
        let t = Instant::now();
        for _ in 0..n {
            f()?;
        }
        println!(
            "{label}: {:.3} ms",
            t.elapsed().as_secs_f64() * 1000.0 / n as f64
        );
        Ok(())
    };
    // Antes: el documento entero en una columna.
    let conn = rusqlite::Connection::open(&path)?;
    time("antes, guardar el documento entero", &mut || {
        let doc = brew_store::to_string(&p)?;
        conn.execute(
            "UPDATE projects SET document = ?2 WHERE id = ?1",
            params![id, doc],
        )?;
        Ok(())
    })?;
    time("antes, abrir el documento entero", &mut || {
        let doc: String =
            conn.query_row("SELECT document FROM projects WHERE id = ?1", [&id], |r| {
                r.get(0)
            })?;
        brew_store::from_str(&doc)?;
        Ok(())
    })?;
    drop(conn);
    time("ahora, guardar sin cambios", &mut || ws.save(&id, &p))?;
    let mut k = 0u32;
    time("ahora, guardar con un cambio en costos", &mut || {
        k += 1;
        p.costs.currency.code = format!("X{k}");
        ws.save(&id, &p)
    })?;
    time("ahora, abrir unido de sus partes", &mut || {
        ws.load(&id).map(|_| ())
    })?;
    Ok(())
}
