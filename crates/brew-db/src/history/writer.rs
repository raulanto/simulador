//! Escritor del historial en su propio hilo, con su propia conexión a la base (WAL): junta lo
//! que llegue en una transacción para no frenar la simulación ni la ventana.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use rusqlite::Connection;

use super::Batch;
use super::write::write;
use crate::error::DbError;

enum Msg {
    Write(Batch),
    /// Avisa cuando todo lo anterior ya está escrito.
    Flush(Sender<()>),
}

pub struct Historian {
    tx: Option<Sender<Msg>>,
    handle: Option<JoinHandle<()>>,
    error: Arc<Mutex<Option<String>>>,
}

fn open(path: &PathBuf) -> Result<Connection, DbError> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(conn)
}

fn run(mut conn: Connection, rx: Receiver<Msg>, error: Arc<Mutex<Option<String>>>) {
    while let Ok(first) = rx.recv() {
        let mut msgs = vec![first];
        msgs.extend(rx.try_iter());
        let mut done = Vec::new();
        let result = (|| -> Result<(), DbError> {
            let tx = conn.transaction()?;
            for m in &msgs {
                match m {
                    Msg::Write(b) => write(&tx, b)?,
                    Msg::Flush(s) => done.push(s.clone()),
                }
            }
            tx.commit()?;
            Ok(())
        })();
        if let Err(e) = result
            && let Ok(mut slot) = error.lock()
        {
            *slot = Some(e.to_string());
        }
        for d in done {
            let _ = d.send(());
        }
    }
}

impl Historian {
    /// Abre su conexión a la base de `path` (ya migrada por `Workspace::open`).
    pub fn spawn(path: impl Into<PathBuf>) -> Result<Self, DbError> {
        let conn = open(&path.into())?;
        let (tx, rx) = channel();
        let error = Arc::new(Mutex::new(None));
        let e = error.clone();
        let handle = std::thread::Builder::new()
            .name("historial".into())
            .spawn(move || run(conn, rx, e))
            .map_err(|e| DbError::Invalid(format!("no arrancó el hilo del historial: {e}")))?;
        Ok(Self {
            tx: Some(tx),
            handle: Some(handle),
            error,
        })
    }

    /// Encola; no espera a que se escriba.
    pub fn send(&self, b: Batch) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Msg::Write(b));
        }
    }

    /// Espera a que todo lo encolado esté en la base.
    pub fn flush(&self) {
        let (s, r) = channel();
        if let Some(tx) = &self.tx
            && tx.send(Msg::Flush(s)).is_ok()
        {
            let _ = r.recv();
        }
    }

    /// El último error de escritura, si hubo (se borra al leerlo).
    pub fn take_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|mut e| e.take())
    }
}

impl Drop for Historian {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
