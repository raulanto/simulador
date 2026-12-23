//! Proyectos en la base del espacio de trabajo (`brew-db`): abrir, guardar, crear desde una
//! plantilla, duplicar, archivar, guardar como plantilla, importar y exportar `.brew.json`.

use std::cell::RefCell;
use std::rc::Rc;

use brew_core::Plant;
use brew_db::Workspace;
use gpui::{Context, PathPromptOptions};
use jiff::Timestamp;

use super::PlantWindow;
use super::session::SimSession;

const DEFAULT_PROJECT: &str = "projects/plantilla-herms.brew.json";

/// Sin argumento: el primer proyecto de la base (al primer arranque, la cervecería). Con una
/// ruta: ese `.brew.json`, sin base. Si la base no abre, la plantilla HERMS del repositorio.
/// El error se muestra en la ventana.
pub fn startup() -> (String, Result<Plant, String>, Option<Db>) {
    let arg = std::env::args().nth(1);
    let db = match &arg {
        Some(_) => None,
        None => match brew_db::Workspace::open(brew_db::default_path()) {
            Ok(ws) => {
                if let Some(copy) = &ws.backup {
                    super::boot_log::report(&format!(
                        "La base pasó a guardar cada proyecto por partes. Antes se copió \
                         completa en {}.",
                        copy.display()
                    ));
                }
                ws.projects(false)
                    .ok()
                    .and_then(|r| r.into_iter().next())
                    .and_then(|r| Some((ws.load(&r.id).ok()?, r.id)))
                    .map(|(p, id)| (p, Db::new(Rc::new(RefCell::new(ws)), id)))
            }
            Err(e) => {
                super::boot_log::report(&format!(
                    "La base no abre ({e}); se usa la plantilla del repositorio."
                ));
                None
            }
        },
    };
    let path = arg.unwrap_or_else(|| DEFAULT_PROJECT.to_string());
    let (project, db) = match db {
        Some((p, db)) => (Ok(p), Some(db)),
        None => (
            brew_store::load(&path).map_err(|e| format!("{path}: {e}")),
            None,
        ),
    };
    let plant = project.and_then(|p| Plant::new(p, Timestamp::now()).map_err(|e| e.to_string()));
    (path, plant, db)
}

/// La base abierta y el proyecto en pantalla.
pub struct Db {
    pub ws: Rc<RefCell<Workspace>>,
    pub project_id: String,
    /// Último `seq` de la bitácora de esta sesión que ya está en la base.
    pub(super) saved_seq: Option<u64>,
    /// Eventos que se leyeron de la base con «Anteriores» (`log_window.rs`).
    pub(super) older: Vec<brew_core::Event>,
    /// Fila de la base del más viejo de `older`; la próxima página va antes.
    pub(super) older_row: Option<i64>,
    /// Ya no hay más anteriores en la base.
    pub(super) older_done: bool,
    /// Estado de la interfaz ya guardado, por clave (para no escribir lo mismo).
    pub ui_saved: std::collections::HashMap<String, String>,
}

impl Db {
    pub fn new(ws: Rc<RefCell<Workspace>>, project_id: String) -> Self {
        Self {
            ws,
            project_id,
            saved_seq: None,
            older: Vec::new(),
            older_row: None,
            older_done: false,
            ui_saved: Default::default(),
        }
    }

    /// Una planta nueva empieza su bitácora en 0: nada de ella está en la base todavía.
    pub fn new_session(&mut self) {
        self.saved_seq = None;
        self.older.clear();
        self.older_row = None;
        self.older_done = false;
    }
}

fn say<T>(result: Result<T, brew_db::DbError>, ok: impl FnOnce(T) -> String) -> String {
    match result {
        Ok(v) => ok(v),
        Err(e) => format!("No se pudo: {e}"),
    }
}

impl PlantWindow {
    /// Guarda en la base (proyecto y bitácora nueva) o, sin base, en el archivo.
    pub fn save(&mut self) {
        let Ok(plant) = &self.plant else { return };
        let Some(db) = &mut self.db else {
            self.status = Some(match brew_store::save(&self.path, &plant.project) {
                Ok(()) => format!("Guardado en {}", self.path),
                Err(e) => format!("No se pudo guardar: {e}"),
            });
            return;
        };
        let fresh: Vec<_> = plant
            .log()
            .all()
            .iter()
            .filter(|e| db.saved_seq.is_none_or(|s| e.seq > s))
            .cloned()
            .collect();
        let mut ws = db.ws.borrow_mut();
        let saved = ws
            .save(&db.project_id, &plant.project)
            .and_then(|()| ws.append_events(&db.project_id, &fresh));
        if saved.is_ok()
            && let Some(last) = fresh.last()
        {
            db.saved_seq = Some(last.seq);
        }
        self.status = Some(say(saved, |n| {
            format!("Guardado en la base ({n} eventos nuevos en la bitácora)")
        }));
    }

    /// Cambia el proyecto en pantalla por el `id` de la base. Cierra el editor de secuencias.
    pub fn open_project(&mut self, id: &str, cx: &mut Context<Self>) {
        self.persist_ui();
        let Some(db) = &self.db else { return };
        let loaded = db.ws.borrow().load(id);
        let project = match loaded {
            Ok(p) => p,
            Err(e) => {
                self.status = Some(format!("No se pudo abrir: {e}"));
                return;
            }
        };
        if let Some(editor) = self.editor.take() {
            let _ = editor.update(cx, |_, window, _| window.remove_window());
        }
        self.close_run();
        self.sim = SimSession::new(&project);
        self.plant = Plant::new(project, Timestamp::now()).map_err(|e| e.to_string());
        self.history.project_id = id.into();
        self.close_dangling_runs();
        self.history_ui = super::history_ui::HistoryUi {
            export_dir: self.history_ui.export_dir.take(),
            ..Default::default()
        };
        self.selected = None;
        self.picked.clear();
        self.sequence = None;
        self.chart = None;
        self.measurement = None;
        self.measure_from = None;
        self.form.material = None;
        self.form.component = None;
        self.fitted = false;
        if let Some(db) = &mut self.db {
            db.project_id = id.into();
            db.new_session();
        }
        self.restore_project_ui();
        self.status = self
            .plant
            .as_ref()
            .ok()
            .map(|p| format!("Abierto «{}»", p.project.name));
    }

    /// El nombre que se escribió en el panel de proyectos, o `fallback`.
    fn typed_name(&self, fallback: &str, cx: &gpui::App) -> String {
        let typed = self.form.text("proyecto-nombre", cx);
        if typed.is_empty() {
            fallback.into()
        } else {
            typed
        }
    }

    pub fn new_from_template(&mut self, template: &str, cx: &mut Context<Self>) {
        let Some(db) = &self.db else { return };
        let ws = db.ws.borrow();
        let name = ws
            .templates()
            .ok()
            .and_then(|t| t.into_iter().find(|t| t.id == template).map(|t| t.name));
        let name = self.typed_name(&name.unwrap_or_default(), cx);
        let created = ws.create_from_template(template, &name);
        drop(ws);
        match created {
            Ok(id) => {
                self.form.clear(&["proyecto-nombre"], cx);
                self.open_project(&id, cx);
            }
            Err(e) => self.status = Some(format!("No se pudo crear: {e}")),
        }
    }

    pub fn duplicate_project(&mut self, id: &str) {
        let Some(db) = &self.db else { return };
        let done = db.ws.borrow().duplicate(id);
        self.status = Some(say(done, |id| format!("Copia creada: {id}")));
    }

    pub fn archive_project(&mut self, id: &str, archived: bool) {
        let Some(db) = &self.db else { return };
        if archived && db.project_id == id {
            self.status = Some("El proyecto abierto no se archiva; abre otro primero.".into());
            return;
        }
        let done = db.ws.borrow().set_archived(id, archived);
        self.status = Some(say(done, |()| {
            if archived {
                "Archivado".into()
            } else {
                "Restaurado".into()
            }
        }));
    }

    pub fn save_as_template(&mut self, cx: &mut Context<Self>) {
        let (Some(db), Ok(plant)) = (&self.db, &self.plant) else {
            return;
        };
        let name = self.typed_name(&format!("Plantilla de {}", plant.project.name), cx);
        let kind = db
            .ws
            .borrow()
            .projects(true)
            .ok()
            .and_then(|r| {
                r.into_iter()
                    .find(|r| r.id == db.project_id)
                    .map(|r| r.kind)
            })
            .unwrap_or_default();
        let done = db.ws.borrow().save_as_template(
            &plant.project,
            &name,
            &kind,
            "Guardada desde un proyecto",
        );
        self.status = Some(say(done, |id| {
            format!("Plantilla «{name}» guardada ({id})")
        }));
    }

    /// `enter`: entra al editor con lo importado; si no, solo lo agrega a la lista.
    /// `package`: una carpeta `.brewproj` en vez de un `.brew.json`. Siempre es un proyecto
    /// nuevo, con id propio.
    pub fn import_project(&mut self, enter: bool, package: bool, cx: &mut Context<Self>) {
        let pick = cx.prompt_for_paths(PathPromptOptions {
            files: !package,
            directories: package,
            multiple: false,
            prompt: Some("Importar".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = pick.await else {
                return;
            };
            let _ = this.update(cx, |w, cx| {
                let Some(db) = &w.db else { return };
                let Some(path) = paths.first() else { return };
                let done = if package {
                    db.ws.borrow().import_package(path)
                } else {
                    db.ws.borrow().import(path)
                };
                match done {
                    Ok(id) if enter => {
                        w.open_project(&id, cx);
                        w.screen = super::Screen::Editor;
                    }
                    Ok(id) => w.status = Some(format!("Importado como «{id}»")),
                    Err(e) => w.status = Some(format!("No se pudo importar: {e}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// `package`: como carpeta `.brewproj` (un archivo por módulo) en vez de `.brew.json`.
    pub fn export_project(&mut self, package: bool, cx: &mut Context<Self>) {
        let Some(db) = &self.db else { return };
        let id = db.project_id.clone();
        let dir = std::env::current_dir().unwrap_or_default();
        let ext = if package { "brewproj" } else { "brew.json" };
        let pick = cx.prompt_for_new_path(&dir, Some(&format!("{id}.{ext}")));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = pick.await else {
                return;
            };
            let _ = this.update(cx, |w, cx| {
                // Lo que está en pantalla, aunque no se haya guardado en la base.
                let Ok(plant) = &w.plant else { return };
                let done = if package {
                    brew_store::package::export(&plant.project, &package_path(path.clone()), &id)
                } else {
                    brew_store::save(&path, &plant.project)
                };
                w.status = Some(match done {
                    Ok(()) => format!("Exportado a {}", path.display()),
                    Err(e) => format!("No se pudo exportar: {e}"),
                });
                cx.notify();
            });
        })
        .detach();
    }
}

/// El paquete siempre termina en `.brewproj`, aunque el diálogo no lo haya puesto.
fn package_path(path: std::path::PathBuf) -> std::path::PathBuf {
    if path.extension().is_some_and(|e| e == "brewproj") {
        path
    } else {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(".brewproj");
        path.with_file_name(name)
    }
}

impl PlantWindow {
    /// Con base, la ventana empieza en la pantalla de inicio.
    pub fn attach(&mut self, db: Option<Db>) {
        if db.is_some() {
            self.screen = super::Screen::Welcome;
        }
        if let Some(db) = &db {
            self.history =
                super::history::Recorder::with_base(db.ws.borrow().path(), &db.project_id);
        }
        self.db = db;
        self.close_dangling_runs();
        self.restore_app_ui();
        self.restore_project_ui();
    }
}

#[cfg(test)]
mod package_tests {
    use std::path::PathBuf;

    #[test]
    fn el_paquete_siempre_termina_en_brewproj() {
        let p = |s: &str| super::package_path(PathBuf::from(s));
        assert_eq!(p("a/Mi.brewproj"), PathBuf::from("a/Mi.brewproj"));
        assert_eq!(p("a/Mi"), PathBuf::from("a/Mi.brewproj"));
        assert_eq!(
            p("a/Mi.brew.json"),
            PathBuf::from("a/Mi.brew.json.brewproj")
        );
    }
}
