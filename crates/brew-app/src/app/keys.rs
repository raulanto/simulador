//! Atajos: Ctrl+Z / Ctrl+Y, Ctrl+D, Ctrl+C / Ctrl+V, Supr, Ctrl+J (panel inferior), Ctrl+W y Ctrl+Tab
//! (pestañas de documento), Ctrl+Mayús+5
//! (dividirlo), R / Mayús+R (girar), F (espejar), Retroceso (quitar el último quiebre al trazar), Esc (soltar el trazo o la herramienta), Enter (cerrar el polígono) y flechas (1 mm, o 10 mm
//! con Mayús). Solo cuando el foco está en la ventana y no en un campo de texto.

use brew_core::Command;
use gpui::Keystroke;

use super::PlantWindow;

/// Lo que pide una tecla.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shortcut {
    Undo,
    Redo,
    Duplicate,
    Copy,
    Paste,
    Delete,
    Nudge(f64, f64),
    Escape,
    /// Muestra u oculta el panel inferior.
    TogglePanel,
    /// Divide el panel inferior.
    Split,
    /// Cierra la pestaña de documento activa.
    CloseTab,
    /// Pasa a la pestaña siguiente.
    NextTab,
    /// Cierra el polígono que se dibuja.
    Finish,
    /// Gira lo seleccionado un cuarto de vuelta (-1: al revés).
    Turn(i32),
    /// Espeja lo seleccionado.
    Mirror,
}

pub fn shortcut(k: &Keystroke) -> Option<Shortcut> {
    let m = &k.modifiers;
    let ctrl = m.control || m.platform;
    let step = if m.shift { 10.0 } else { 1.0 };
    Some(match (ctrl, k.key.as_str()) {
        (true, "z") if m.shift => Shortcut::Redo,
        (true, "z") => Shortcut::Undo,
        (true, "y") => Shortcut::Redo,
        (true, "5" | "%") if m.shift => Shortcut::Split,
        (true, "j") => Shortcut::TogglePanel,
        (true, "w") => Shortcut::CloseTab,
        (true, "tab") => Shortcut::NextTab,
        (true, "d") => Shortcut::Duplicate,
        (true, "c") => Shortcut::Copy,
        (true, "v") => Shortcut::Paste,
        (false, "delete" | "backspace") => Shortcut::Delete,
        (false, "left") => Shortcut::Nudge(-step, 0.0),
        (false, "right") => Shortcut::Nudge(step, 0.0),
        (false, "up") => Shortcut::Nudge(0.0, -step),
        (false, "down") => Shortcut::Nudge(0.0, step),
        (false, "escape") => Shortcut::Escape,
        (false, "enter") => Shortcut::Finish,
        (false, "r") if m.shift => Shortcut::Turn(-1),
        (false, "r") => Shortcut::Turn(1),
        (false, "f") => Shortcut::Mirror,
        _ => return None,
    })
}

impl PlantWindow {
    /// Devuelve si la tecla se usó.
    pub fn key(&mut self, k: &Keystroke, cx: &mut gpui::Context<Self>) -> bool {
        if self.screen == super::Screen::Welcome && self.splash && k.key == "enter" {
            self.enter_home();
            cx.notify();
            return true;
        }
        let ctrl = k.modifiers.control || k.modifiers.platform;
        if ctrl && k.key == "," {
            self.open_prefs();
            cx.notify();
            return true;
        }
        if self.screen == super::Screen::Preferences && k.key == "escape" {
            self.close_prefs();
            cx.notify();
            return true;
        }
        if self.screen != super::Screen::Editor {
            return false;
        }
        let Some(s) = shortcut(k) else { return false };
        // Con un documento a la vista, las teclas del plano no tocan el plano escondido.
        let on_plan = self.form.sheet.is_none();
        if !on_plan
            && matches!(
                s,
                Shortcut::Duplicate
                    | Shortcut::Copy
                    | Shortcut::Paste
                    | Shortcut::Delete
                    | Shortcut::Nudge(..)
                    | Shortcut::Turn(_)
                    | Shortcut::Mirror
            )
        {
            return false;
        }
        match s {
            Shortcut::Undo => self.run(Command::Undo),
            Shortcut::Redo => self.run(Command::Redo),
            Shortcut::Duplicate => self.duplicate(),
            Shortcut::Copy => self.copy(),
            Shortcut::Paste => self.paste(),
            Shortcut::Delete if self.wiring_back() => {}
            Shortcut::Delete => self.delete_selection(),
            Shortcut::Turn(q) => self.turn_selection(q, false),
            Shortcut::Mirror => self.turn_selection(0, true),
            Shortcut::Nudge(dx, dy) => self.nudge(dx, dy),
            Shortcut::TogglePanel => self.show_bottom = !self.show_bottom,
            Shortcut::CloseTab => self.close_active(),
            Shortcut::NextTab => self.next_tab(),
            Shortcut::Split => {
                self.show_bottom = true;
                self.dock.split_active();
            }
            Shortcut::Finish => self.pid_finish(cx),
            Shortcut::Escape => {
                // Primero suelta el trazo a medias; con nada a medias, vuelve a seleccionar.
                if !self.pid.draw.is_empty() {
                    self.pid_cancel();
                    return true;
                }
                if super::pid::draws(self.tool) {
                    self.set_tool(super::Tool::Select);
                }
                self.picked.clear();
                self.selected = None;
                self.selected_pipe = None;
                self.gesture = super::Gesture::Idle;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &'static str) -> Option<Shortcut> {
        let k = Keystroke::parse(text).map_err(|e| e.to_string());
        k.ok().as_ref().and_then(shortcut)
    }

    #[test]
    fn keys_map_to_shortcuts() {
        assert_eq!(key("ctrl-z"), Some(Shortcut::Undo));
        assert_eq!(key("ctrl-shift-z"), Some(Shortcut::Redo));
        assert_eq!(key("ctrl-y"), Some(Shortcut::Redo));
        assert_eq!(key("ctrl-d"), Some(Shortcut::Duplicate));
        assert_eq!(key("delete"), Some(Shortcut::Delete));
        assert_eq!(key("ctrl-shift-5"), Some(Shortcut::Split));
        assert_eq!(key("ctrl-j"), Some(Shortcut::TogglePanel));
        assert_eq!(key("r"), Some(Shortcut::Turn(1)));
        assert_eq!(key("shift-r"), Some(Shortcut::Turn(-1)));
        assert_eq!(key("f"), Some(Shortcut::Mirror));
        assert_eq!(key("left"), Some(Shortcut::Nudge(-1.0, 0.0)));
        assert_eq!(key("shift-down"), Some(Shortcut::Nudge(0.0, 10.0)));
        assert_eq!(key("a"), None);
    }
}
