//! Bitácora en memoria con ventana (`HistorySettings::log_window`, esquema 26): lo que sobra
//! pasa a la base y se olvida en memoria; «Anteriores» lo vuelve a leer por páginas. Sin base
//! no se olvida nada.

use brew_core::Event;
use brew_core::history::MIN_LOG_WINDOW;

use super::PlantWindow;

/// Eventos por página al pedir los anteriores.
const PAGE: usize = 500;

impl PlantWindow {
    /// Pasa a la base lo que no estaba y olvida lo viejo si la bitácora en memoria pasa de su
    /// ventana (con un 10 % de holgura, para no hacerlo en cada llamada). Cada 2 s.
    pub fn spill_log(&mut self) {
        let Ok(plant) = &mut self.plant else { return };
        let window = plant.project.settings.history.log_window as usize;
        if window == 0 || plant.log().all().len() <= window + window / 10 {
            return;
        }
        let Some(db) = &mut self.db else {
            if !self.log_warned {
                self.log_warned = true;
                self.status = Some(format!(
                    "Sin base del espacio de trabajo: la bitácora pasa de {window} eventos y \
                     se queda toda en memoria"
                ));
            }
            return;
        };
        let fresh = plant.log().since(db.saved_seq.map_or(0, |s| s + 1));
        if let Some(last) = fresh.last().map(|e| e.seq) {
            if let Err(e) = db.ws.borrow_mut().append_events(&db.project_id, fresh) {
                self.status = Some(format!("La bitácora no pasó a la base: {e}"));
                return;
            }
            db.saved_seq = Some(last);
        }
        let saved = db.saved_seq.map_or(0, |s| s + 1);
        plant.trim_log(saved, window.max(MIN_LOG_WINDOW as usize));
    }

    /// Lee de la base la página de eventos anterior a lo que ya se ve.
    pub fn load_older_log(&mut self) {
        let (Ok(plant), Some(db)) = (&self.plant, &mut self.db) else {
            return;
        };
        let ws = db.ws.borrow();
        let before = match db.older_row {
            Some(row) => Some(row),
            None => {
                let first = plant.log().first_seq();
                match ws.event_row(&db.project_id, first) {
                    Ok(Some(row)) => Some(row),
                    _ if first > 0 => ws
                        .event_row(&db.project_id, first - 1)
                        .ok()
                        .flatten()
                        .map(|r| r + 1),
                    _ => None,
                }
            }
        };
        let page = match before.map(|b| ws.events_before(&db.project_id, b, PAGE)) {
            Some(Ok(page)) => page,
            Some(Err(e)) => {
                drop(ws);
                self.status = Some(format!("No se pudo leer la bitácora de la base: {e}"));
                return;
            }
            None => Vec::new(),
        };
        drop(ws);
        db.older_done = page.len() < PAGE;
        if let Some((row, _)) = page.first() {
            db.older_row = Some(*row);
        }
        let mut older: Vec<Event> = page.into_iter().map(|(_, e)| e).collect();
        older.append(&mut db.older);
        db.older = older;
    }

    /// Eventos leídos de la base con «Anteriores», del más viejo al más nuevo.
    pub fn older_log(&self) -> &[Event] {
        self.db.as_ref().map_or(&[], |d| &d.older)
    }

    /// Si hay eventos que ya no están en memoria y no se han leído.
    pub fn has_older_log(&self) -> bool {
        let Some(db) = &self.db else { return false };
        let Ok(plant) = &self.plant else { return false };
        plant.log().first_seq() > 0 && !db.older_done
    }
}
