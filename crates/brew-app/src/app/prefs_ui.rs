//! La pantalla «Configuración de la aplicación»: abrirla y cerrarla, cambiar un ajuste,
//! guardarlo en la base y aplicarlo al tema y a la ventana en el siguiente cuadro.

use ely_gpui_component::theme::{ActiveTheme, Density, Mode, Theme};
use gpui::{App, Context, Window, WindowAppearance, px};

use super::prefs::{self, Category, Prefs, Value};
use super::{PlantWindow, Screen};

pub struct PrefsUi {
    pub back: Screen,
    pub category: Category,
    pub advanced: bool,
    /// Restablecer que espera su confirmación en línea («todo» o un id).
    pub confirm: Option<&'static str>,
    /// Resultado de la última acción (respaldo, restablecer).
    pub message: Option<String>,
    /// Hay que aplicar los ajustes en el próximo cuadro (hace falta la ventana).
    pub pending: bool,
    /// Lo que se aplicó: si cambia sin pasar por aquí, fue el botón del sol y la luna.
    dark: bool,
}

impl Default for PrefsUi {
    fn default() -> Self {
        Self {
            back: Screen::Welcome,
            category: Category::Appearance,
            advanced: false,
            confirm: None,
            message: None,
            pending: true,
            dark: false,
        }
    }
}

impl PlantWindow {
    pub fn open_prefs(&mut self) {
        if self.screen != Screen::Preferences {
            self.prefs_ui.back = self.screen;
            self.screen = Screen::Preferences;
        }
        self.prefs_ui.confirm = None;
        self.prefs_ui.message = None;
    }

    pub fn close_prefs(&mut self) {
        self.screen = self.prefs_ui.back;
    }

    /// Lee los ajustes de la base. Sin la clave, el ajuste de bienvenida sale del estado
    /// de la app anterior, donde vivía.
    pub fn restore_prefs(&mut self, old_splash: Option<bool>) {
        let saved = self
            .db
            .as_ref()
            .and_then(|db| db.ws.borrow().ui_state(prefs::KEY).ok().flatten());
        self.prefs = Prefs::load(saved.as_deref(), old_splash);
        self.splash &= self.prefs.show_splash;
        self.prefs_ui.pending = true;
    }

    fn save_prefs(&mut self) {
        let json = serde_json::to_string(&self.prefs).unwrap_or_default();
        if let Some(db) = &self.db {
            let _ = db.ws.borrow_mut().set_ui_state(prefs::KEY, &json);
        }
        self.prefs_ui.pending = true;
    }

    pub fn set_pref(&mut self, id: &str, v: Value) {
        match self.prefs.set(id, v) {
            Ok(()) => self.save_prefs(),
            Err(e) => self.prefs_ui.message = Some(e),
        }
    }

    pub fn reset_pref(&mut self, id: &str) {
        self.prefs.reset(id);
        self.save_prefs();
    }

    pub fn reset_pref_category(&mut self, c: Category) {
        self.prefs.reset_category(c);
        self.save_prefs();
    }

    /// Todos los ajustes de la app a su predeterminado. No toca proyectos, datos ni paneles.
    pub fn reset_all_prefs(&mut self) {
        self.prefs = Prefs::default();
        self.save_prefs();
        self.prefs_ui.message = Some("Ajustes de la aplicación restablecidos.".into());
    }

    /// Anchos y visibilidad de los paneles, como al instalar.
    pub fn reset_panels(&mut self) {
        self.panels = super::resize::PanelSizes::default();
        self.show_side = true;
        self.show_inspector = true;
        self.show_bottom = true;
        self.show_map = true;
        self.prefs_ui.message = Some("Acomodo de los paneles restablecido.".into());
    }

    pub fn backup_now(&mut self) {
        let Some(db) = &self.db else { return };
        let r = db.ws.borrow().backup_now();
        self.prefs_ui.message = Some(match r {
            Ok(p) => format!("Respaldo hecho: {}", p.display()),
            Err(e) => format!("No se pudo respaldar: {e}"),
        });
    }

    /// Cada cuadro: aplica lo pendiente y sigue al botón del tema si lo usaron.
    pub fn apply_prefs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark_now = cx.theme().is_dark();
        if !self.prefs_ui.pending {
            if dark_now != self.prefs_ui.dark {
                self.prefs.theme = if dark_now { "oscuro" } else { "claro" }.into();
                self.save_prefs();
                self.prefs_ui.pending = false;
                self.prefs_ui.dark = dark_now;
            }
            return;
        }
        self.prefs_ui.pending = false;
        let p = &self.prefs;
        let dark = match p.theme.as_str() {
            "oscuro" => true,
            // shortcut: se lee al aplicar; un cambio del sistema con la app abierta no se sigue.
            "sistema" => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
            _ => false,
        };
        self.prefs_ui.dark = dark;
        let mode = if dark { Mode::Dark } else { Mode::Light };
        if cx.theme().mode() != mode {
            Theme::set_mode(mode, cx);
        }
        if cx.theme().high_contrast() != p.high_contrast {
            Theme::set_high_contrast(p.high_contrast, cx);
        }
        if cx.theme().color_blind_safe() != p.color_blind {
            Theme::set_color_blind_safe(p.color_blind, cx);
        }
        apply_theme_fields(p, cx);
        window.set_rem_size(px(16.0 * p.scale_factor()));
        cx.refresh_windows();
    }
}

fn apply_theme_fields(p: &Prefs, cx: &mut App) {
    let t = cx.global_mut::<Theme>();
    t.density = match p.density.as_str() {
        "compacta" => Density::Compact,
        "amplia" => Density::Comfortable,
        _ => Density::Standard,
    };
    t.reduced_motion = p.reduced_motion;
    t.scrollbars_shown = p.scrollbars;
}
