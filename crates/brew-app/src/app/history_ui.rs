//! Estado y acciones de la pestaña «Historial» (ADR 0009): filtros, corridas elegidas, tags de
//! la tendencia y su acercamiento, exportar a CSV y pasar un `.brew.json` suelto a la base.
//! Lo leído de la base se guarda aquí y se relee solo al cambiar algo.

use std::cell::RefCell;
use std::rc::Rc;

use brew_db::history::{RunFilter, RunKind, RunRow, Trend};

use super::PlantWindow;

#[derive(Default)]
pub struct HistoryUi {
    pub kind: Option<RunKind>,
    /// Días hacia atrás; 0 = todo.
    pub days: u32,
    pub scenario: Option<String>,
    pub runs: Vec<RunRow>,
    pub loaded: bool,
    /// Corridas elegidas; la primera es la del detalle.
    pub picked: Vec<String>,
    /// Tags en la tendencia.
    pub tags: Vec<String>,
    /// Tags con lecturas en las corridas elegidas.
    pub available: Vec<String>,
    /// 0: toda la corrida; 1: primera hora; 2: primeros 10 min.
    pub zoom: u8,
    /// Por corrida y tag: la tendencia.
    pub trends: Vec<(String, String, Trend)>,
    pub size_bytes: i64,
}

impl HistoryUi {
    pub fn window_s(&self) -> f64 {
        match self.zoom {
            1 => 3600.0,
            2 => 600.0,
            _ => f64::MAX,
        }
    }
}

impl PlantWindow {
    /// Relee corridas, tags y tendencias de la base.
    pub fn history_reload(&mut self) {
        let Some(db) = &self.db else {
            self.history_ui.loaded = true;
            return;
        };
        let ui = &mut self.history_ui;
        let ws = db.ws.borrow();
        let since_ms = (ui.days > 0)
            .then(|| jiff::Timestamp::now().as_millisecond() - i64::from(ui.days) * 86_400_000);
        let f = RunFilter {
            kind: ui.kind,
            since_ms,
            scenario: ui.scenario.clone(),
        };
        let mut read = || -> Result<(), brew_db::DbError> {
            ui.runs = ws.runs(&db.project_id, &f)?;
            ui.size_bytes = ws.size_bytes()?;
            ui.available.clear();
            for id in &ui.picked {
                for t in ws.run_tags(id)? {
                    if !ui.available.contains(&t) {
                        ui.available.push(t);
                    }
                }
            }
            ui.available.sort();
            ui.tags.retain(|t| ui.available.contains(t));
            if ui.tags.is_empty()
                && let Some(t) = ui.available.first()
            {
                ui.tags.push(t.clone());
            }
            ui.trends.clear();
            for id in &ui.picked {
                for tag in &ui.tags {
                    let t = ws.run_trend(id, tag, 0.0, ui.window_s())?;
                    ui.trends.push((id.clone(), tag.clone(), t));
                }
            }
            Ok(())
        };
        if let Err(e) = read() {
            self.status = Some(format!("No se pudo leer el historial: {e}"));
        }
        self.history_ui.loaded = true;
    }

    /// Elige o suelta corridas; las réplicas de una corrida de experimento van juntas.
    pub fn history_pick(&mut self, ids: Vec<String>) {
        let p = &mut self.history_ui.picked;
        if ids.iter().all(|id| p.contains(id)) {
            p.retain(|x| !ids.contains(x));
        } else {
            for id in ids {
                if !p.contains(&id) {
                    p.push(id);
                }
            }
        }
        self.history_reload();
    }

    pub fn history_tag(&mut self, tag: String) {
        let t = &mut self.history_ui.tags;
        match t.iter().position(|x| *x == tag) {
            Some(i) => {
                t.remove(i);
            }
            None => t.push(tag),
        }
        self.history_reload();
    }

    /// Lecturas, eventos y estadísticas de la corrida en tres CSV junto al proyecto.
    pub fn history_export(&mut self, run_id: &str) -> String {
        let Some(db) = &self.db else {
            return "Sin base no hay historial que exportar.".into();
        };
        let ws = db.ws.borrow();
        let safe: String = run_id
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let dir = std::env::current_dir().unwrap_or_default();
        let mut written = Vec::new();
        for (part, text) in [
            ("lecturas", ws.samples_csv(run_id)),
            ("eventos", ws.events_csv(run_id)),
            ("estadisticas", ws.report_csv(run_id)),
        ] {
            let path = dir.join(format!("corrida-{safe}-{part}.csv"));
            match text.map(|t| std::fs::write(&path, t)) {
                Ok(Ok(())) => written.push(path.display().to_string()),
                Ok(Err(e)) => return format!("No se pudo escribir {}: {e}", path.display()),
                Err(e) => return format!("No se pudo leer la corrida: {e}"),
            }
        }
        format!("Exportado: {}", written.join(", "))
    }

    /// Un `.brew.json` suelto pasa a la base del espacio de trabajo con lo grabado en memoria.
    pub fn history_to_base(&mut self) {
        let Ok(plant) = &self.plant else { return };
        let path = brew_db::default_path();
        let result = (|| -> Result<(String, brew_db::Workspace), brew_db::DbError> {
            let mut ws = brew_db::Workspace::open(&path)?;
            let id = ws.create(
                &plant.project,
                &plant.project.settings.general.industry,
                None,
            )?;
            ws.save(&id, &plant.project)?;
            Ok((id, ws))
        })();
        match result {
            Ok((id, ws)) => {
                let moved = self.history.attach(&path, &id);
                self.db = Some(super::workspace::Db::new(
                    Rc::new(RefCell::new(ws)),
                    id.clone(),
                ));
                self.status = Some(match moved {
                    Ok(n) => format!(
                        "Proyecto guardado en la base como «{id}»; {n} lotes del historial pasaron a ella."
                    ),
                    Err(e) => format!("El proyecto pasó a la base, pero el historial no: {e}"),
                });
                self.history_reload();
            }
            Err(e) => self.status = Some(format!("No se pudo guardar en la base: {e}")),
        }
    }
}
