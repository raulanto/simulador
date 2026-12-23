//! Estado y acciones de la pantalla de inicio: filtros de la lista, diálogos de renombrar y
//! borrar, y volver al inicio desde el editor (con aviso si hay cambios sin guardar).

use gpui::Context;

use super::{PlantWindow, Screen};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Active,
    Archived,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sort {
    #[default]
    Date,
    Name,
}

/// Diálogo abierto en el inicio.
#[derive(Debug, Clone, PartialEq)]
pub enum Dialog {
    Rename {
        id: String,
        name: String,
    },
    /// Borrar pide escribir el nombre exacto.
    Delete {
        id: String,
        name: String,
    },
    /// Volver al inicio con cambios sin guardar.
    Leave,
}

pub const FIELDS: [(&str, &str); 3] = [
    ("inicio-buscar", "Buscar por nombre, tipo o descripción"),
    ("prefs-buscar", "Buscar un ajuste"),
    ("inicio-dialogo", "Nombre"),
];

#[derive(Default)]
pub struct Home {
    /// Tipo de proceso elegido en el filtro; `None`: todos.
    pub kind: Option<String>,
    pub status: Status,
    pub sort: Sort,
    /// Tarjetas o tabla.
    pub table: bool,
    pub dialog: Option<Dialog>,
    pub error: Option<String>,
}

impl PlantWindow {
    /// Deja la pantalla de entrada y muestra el inicio.
    pub fn enter_home(&mut self) {
        self.splash = false;
    }

    /// Abre un proyecto desde el inicio y entra al editor.
    pub fn enter_project(&mut self, id: &str, cx: &mut Context<Self>) {
        let same = self.db.as_ref().is_some_and(|d| d.project_id == id) && self.plant.is_ok();
        if !same {
            self.open_project(id, cx);
        }
        if self.plant.is_ok() {
            self.screen = Screen::Editor;
        }
    }

    /// Lo que está en pantalla difiere de lo guardado en la base.
    pub fn unsaved(&self) -> bool {
        let (Some(db), Ok(plant)) = (&self.db, &self.plant) else {
            return false;
        };
        db.ws.borrow().load(&db.project_id).ok().as_ref() != Some(&plant.project)
    }

    pub fn go_home(&mut self) {
        if self.unsaved() {
            self.home.dialog = Some(Dialog::Leave);
        } else {
            self.sim.running = false;
            self.screen = Screen::Welcome;
        }
        self.home.error = None;
    }

    /// «Volver al inicio» del diálogo: `save` guarda antes de salir.
    pub fn leave(&mut self, save: bool, discard: bool) {
        if save {
            self.save();
        }
        if discard && let Some(db) = &mut self.db {
            // Lo descartado vuelve a como está en la base.
            let id = db.project_id.clone();
            let loaded = db.ws.borrow().load(&id);
            if let Ok(p) = loaded {
                db.new_session();
                if let Ok(plant) = &self.plant {
                    self.history.close(plant, self.sim.time_s());
                }
                self.sim = super::session::SimSession::new(&p);
                self.plant =
                    brew_core::Plant::new(p, jiff::Timestamp::now()).map_err(|e| e.to_string());
            }
        }
        self.home.dialog = None;
        self.sim.running = false;
        self.screen = Screen::Welcome;
    }

    pub fn ask(&mut self, dialog: Dialog, cx: &mut Context<Self>) {
        let text = match &dialog {
            Dialog::Rename { name, .. } => name.clone(),
            _ => String::new(),
        };
        if let Some(f) = self.form.field("inicio-dialogo") {
            f.update(cx, |f, cx| f.set_text(text, cx));
        }
        self.home.error = None;
        self.home.dialog = Some(dialog);
    }

    /// Confirma renombrar o borrar con lo escrito en el diálogo.
    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        let typed = self.form.text("inicio-dialogo", cx);
        let (Some(db), Some(dialog)) = (&self.db, self.home.dialog.clone()) else {
            return;
        };
        let open = db.project_id.clone();
        let done = match &dialog {
            Dialog::Rename { id, .. } => db.ws.borrow_mut().rename(id, &typed),
            Dialog::Delete { id, .. } if *id == open => Err(brew_db::DbError::Invalid(
                "el proyecto abierto no se borra; abre otro primero".into(),
            )),
            Dialog::Delete { id, .. } => db.ws.borrow_mut().delete(id, &typed),
            Dialog::Leave => Ok(()),
        };
        match done {
            Ok(()) => {
                if let Dialog::Rename { id, .. } = &dialog
                    && *id == open
                    && let Ok(plant) = &mut self.plant
                {
                    // El abierto se queda con el nombre nuevo, sin perder lo no guardado.
                    plant.project.name = typed.trim().into();
                }
                self.home.dialog = None;
            }
            Err(e) => self.home.error = Some(e.to_string()),
        }
    }

    pub fn export_from_home(&mut self, id: &str, package: bool, cx: &mut Context<Self>) {
        self.enter_project(id, cx);
        self.screen = Screen::Welcome;
        self.export_project(package, cx);
    }
}
