//! Estado de la interfaz entre sesiones, en la base del espacio de trabajo: anchos y
//! visibilidad de paneles y la franja para toda la app; capas y encuadre del plano por
//! proyecto. Se guarda solo cuando cambia (lo revisa el reloj de la ventana).

use brew_db::project_ui_key;
use ely_gpui_component::canvas::Viewport;
use serde::{Deserialize, Serialize};

use super::PlantWindow;
use super::store_form::Sheet;
use crate::views::side_panel::{side_from_id, side_id};

const APP_KEY: &str = "app";

/// Lo de toda la app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppUi {
    pub side_px: f32,
    pub inspector_px: f32,
    pub bottom_px: f32,
    pub list_px: f32,
    pub show_side: bool,
    pub show_inspector: bool,
    pub show_bottom: bool,
    pub show_map: bool,
    /// Vista del panel derecho (id de `RightView`). Los campos viejos de la franja de arriba
    /// (`strip_pinned`, `strip_hidden`) se ignoran al leer: la franja ya no existe.
    pub right: String,
    /// Sección de la barra lateral (id de `side_panel`).
    pub side: String,
    /// Última carpeta donde se exportó el historial a CSV.
    pub export_dir: String,
    /// Mostrar la pantalla de entrada al iniciar.
    pub show_splash: bool,
}

impl Default for AppUi {
    fn default() -> Self {
        let p = super::resize::PanelSizes::default();
        Self {
            side_px: p.side,
            inspector_px: p.inspector,
            bottom_px: p.bottom,
            list_px: p.list,
            show_side: true,
            show_inspector: true,
            show_bottom: true,
            show_map: true,
            right: String::new(),
            side: String::new(),
            export_dir: String::new(),
            show_splash: true,
        }
    }
}

/// Lo de un proyecto: encuadre y capas del plano. Las capas faltantes quedan encendidas.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectUi {
    /// Esquina superior izquierda (unidades del lienzo) y zoom.
    pub view: Option<(f32, f32, f32)>,
    pub layers: Vec<(String, bool)>,
    /// Capas bloqueadas, un bit por fila de `views::layer_kinds`.
    pub locked: u16,
    /// Pestañas de documento abiertas (las que no dependen de algo elegido) y la activa.
    pub docs: Vec<String>,
    pub active: Option<String>,
    /// Primeros pasos ocultos y pestañas abiertas alguna vez (marcan los pasos).
    pub steps_hidden: bool,
    pub seen: Vec<String>,
    /// Subpestaña elegida («Configurar» = `true`) y modo avanzado, por pestaña (P2).
    pub configure: std::collections::BTreeMap<String, bool>,
    pub advanced: std::collections::BTreeMap<String, bool>,
}

/// Pestañas que se pueden volver a abrir solas: no dependen de un sensor, una línea o un
/// formulario a medias.
const REOPEN: [Sheet; 14] = [
    Sheet::LineList,
    Sheet::LoadList,
    Sheet::MaterialsPage,
    Sheet::LotsPage,
    Sheet::UsersPage,
    Sheet::Legend,
    Sheet::NamingGuide,
    Sheet::Formulas,
    Sheet::Sheets,
    Sheet::Costs,
    Sheet::Maintenance,
    Sheet::Packaging,
    Sheet::Supply,
    Sheet::Transport,
];

/// Un zoom dentro del rango de Ely (fuera, `Viewport::new` no lo admite).
fn view_of((x, y, zoom): (f32, f32, f32)) -> Option<Viewport> {
    let (least, most) = Viewport::ZOOMS;
    (x.is_finite() && y.is_finite() && (least..=most).contains(&zoom))
        .then(|| Viewport::new(x, y, zoom))
}

impl PlantWindow {
    fn layer_flags(&mut self) -> [(&'static str, &mut bool); 13] {
        let p = &mut self.pid;
        [
            ("instrumentos", &mut self.show_instruments),
            ("simbolos", &mut self.show_symbols),
            ("designaciones", &mut self.show_pipe_labels),
            ("areas", &mut p.show_areas),
            ("senales", &mut p.show_signals),
            ("anotaciones", &mut p.show_notes),
            ("guias", &mut p.show_guides),
            ("tuberias", &mut p.show_pipes),
            ("sensores-tuberia", &mut p.show_pipe_sensors),
            ("equipos", &mut p.show_equipment),
            ("lecturas", &mut p.show_readings),
            ("hoja", &mut p.show_sheet),
            ("rutas", &mut p.show_routes),
        ]
    }

    fn app_ui(&self) -> AppUi {
        AppUi {
            side_px: self.panels.side,
            inspector_px: self.panels.inspector,
            bottom_px: self.panels.bottom,
            list_px: self.panels.list,
            show_side: self.show_side,
            show_inspector: self.show_inspector,
            show_bottom: self.show_bottom,
            show_map: self.show_map,
            right: self.right.id().to_string(),
            side: side_id(self.side).into(),
            export_dir: self
                .history_ui
                .export_dir
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            // Vive en `prefs`; se sigue escribiendo para una app anterior.
            show_splash: self.prefs.show_splash,
        }
    }

    fn project_ui(&mut self) -> ProjectUi {
        let v = self.viewport;
        let view = self.fitted.then_some((v.x, v.y, v.zoom));
        let layers = self
            .layer_flags()
            .into_iter()
            .map(|(k, f)| (k.to_string(), *f))
            .collect();
        let docs = self
            .form
            .open
            .iter()
            .filter(|s| REOPEN.contains(s))
            .map(|s| s.id().to_string())
            .collect();
        let active = self
            .form
            .sheet
            .filter(|s| REOPEN.contains(s))
            .map(|s| s.id().to_string());
        ProjectUi {
            view,
            layers,
            locked: self.pid.locked,
            docs,
            active,
            steps_hidden: self.steps.hidden,
            seen: self.steps.seen.clone(),
            configure: self.config_ui.configure.clone(),
            advanced: self.config_ui.advanced.clone(),
        }
    }

    /// Lo guardado para la app, al abrir la base.
    pub fn restore_app_ui(&mut self) {
        let Some(db) = &self.db else { return };
        let saved = db.ws.borrow().ui_state(APP_KEY).ok().flatten();
        let ui = saved.and_then(|s| serde_json::from_str::<AppUi>(&s).ok());
        self.restore_prefs(ui.as_ref().map(|u| u.show_splash));
        let Some(ui) = ui else {
            return;
        };
        self.panels.side = ui.side_px;
        self.panels.inspector = ui.inspector_px;
        self.panels.bottom = ui.bottom_px;
        self.panels.list = ui.list_px;
        self.show_side = ui.show_side;
        self.show_inspector = ui.show_inspector;
        self.show_bottom = ui.show_bottom;
        self.show_map = ui.show_map;
        if !ui.export_dir.is_empty() {
            self.history_ui.export_dir = Some(ui.export_dir.clone().into());
        }
        if let Some(v) = super::right::RightView::from_id(&ui.right) {
            self.right = v;
        }
        match side_from_id(&ui.side) {
            // Esas secciones ya no tienen panel: se abre su pestaña.
            Some(side) if crate::views::side_panel::page_of(side).is_some() => {
                if ui.show_side
                    && let Some(page) = crate::views::side_panel::page_of(side)
                    && side != super::Side::Experiments
                {
                    self.open_sheet(page);
                }
                self.show_side = false;
            }
            Some(side) => self.side = side,
            None => {}
        }
        // Secuencias, tablero e interbloqueos se fueron al panel derecho (mismo id para los
        // dos últimos): quien los tenía abiertos a la izquierda los ve ahí.
        let moved = match ui.side.as_str() {
            "secuencias" => Some(super::right::RightView::Sequences),
            id => super::right::RightView::from_id(id),
        };
        if let Some(v) = moved {
            if ui.show_side {
                self.right = v;
                self.show_inspector = true;
            }
            self.show_side = false;
        }
    }

    /// Lo guardado para el proyecto abierto: capas y encuadre (sin encuadre, se encuadra todo).
    pub fn restore_project_ui(&mut self) {
        let Some(db) = &self.db else { return };
        let key = project_ui_key(&db.project_id);
        let saved = db.ws.borrow().ui_state(&key).ok().flatten();
        let ui = saved
            .and_then(|s| serde_json::from_str::<ProjectUi>(&s).ok())
            .unwrap_or_default();
        self.pid.locked = ui.locked;
        self.steps = super::guide::StepsUi {
            hidden: ui.steps_hidden,
            seen: ui.seen.clone(),
        };
        self.config_ui = super::config_mode::ConfigUi {
            configure: ui.configure.clone(),
            advanced: ui.advanced.clone(),
        };
        let sheet = |id: &String| Sheet::from_id(id).filter(|s| REOPEN.contains(s));
        self.form.open = ui.docs.iter().filter_map(sheet).collect();
        self.form.sheet = ui.active.as_ref().and_then(sheet);
        for (k, flag) in self.layer_flags() {
            *flag = ui.layers.iter().find(|(n, _)| n == k).is_none_or(|l| l.1);
        }
        match ui.view.and_then(view_of) {
            Some(v) => {
                self.viewport = v;
                self.fitted = true;
            }
            None => self.fitted = false,
        }
    }

    /// Guarda lo que cambió desde la última vez. Sin base no guarda nada.
    pub fn persist_ui(&mut self) {
        let Some(id) = self.db.as_ref().map(|d| d.project_id.clone()) else {
            return;
        };
        let app = serde_json::to_string(&self.app_ui()).unwrap_or_default();
        let project = serde_json::to_string(&self.project_ui()).unwrap_or_default();
        let key = project_ui_key(&id);
        let Some(db) = &mut self.db else { return };
        let mut ws = db.ws.borrow_mut();
        for (k, v) in [(APP_KEY.to_string(), app), (key, project)] {
            if db.ui_saved.get(&k) != Some(&v) && ws.set_ui_state(&k, &v).is_ok() {
                db.ui_saved.insert(k, v);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_or_bad_values_fall_back() {
        let ui: ProjectUi = serde_json::from_str("{}").unwrap_or_default();
        assert_eq!(ui, ProjectUi::default());
        assert!(view_of((0.0, 0.0, 99.0)).is_none());
        assert!(view_of((f32::NAN, 0.0, 1.0)).is_none());
        assert!(view_of((10.0, 5.0, 0.5)).is_some());
        let app: AppUi = serde_json::from_str("{\"side_px\":300.0}").unwrap_or_default();
        assert_eq!((app.side_px, app.show_bottom), (300.0, true));
        // Un estado guardado antes de la pantalla de entrada la muestra.
        assert!(app.show_splash);
    }
}
