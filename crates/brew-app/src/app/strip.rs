//! Franja de estado bajo la barra de título: pestañas (hoy «Proceso»), fijada (siempre abierta)
//! o compacta (una línea que se abre al pasar el mouse), u oculta del todo. Para agregar una
//! pestaña: una variante en `StripTab`, su id y nombre aquí, y su vista en `views::status_strip`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StripTab {
    /// Etapa actual, avance de sus condiciones y «Forzar».
    #[default]
    Process,
}

impl StripTab {
    pub const ALL: [StripTab; 1] = [StripTab::Process];

    pub fn id(self) -> &'static str {
        match self {
            StripTab::Process => "proceso",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StripTab::Process => "Proceso",
        }
    }

    pub fn from_id(id: &str) -> Option<StripTab> {
        StripTab::ALL.into_iter().find(|t| t.id() == id)
    }
}

pub struct Strip {
    pub tab: StripTab,
    pub pinned: bool,
    pub hidden: bool,
    /// Abierta por el mouse mientras no está fijada.
    pub peek: bool,
}

impl Default for Strip {
    fn default() -> Self {
        Strip {
            tab: StripTab::Process,
            pinned: true,
            hidden: false,
            peek: false,
        }
    }
}

impl Strip {
    /// Si se ve el contenido completo de la pestaña (y no solo su línea).
    pub fn expanded(&self) -> bool {
        !self.hidden && (self.pinned || self.peek)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_shows_all_unpinned_only_on_peek_hidden_never() {
        let mut s = Strip::default();
        assert!(s.expanded());
        s.pinned = false;
        assert!(!s.expanded());
        s.peek = true;
        assert!(s.expanded());
        s.hidden = true;
        assert!(!s.expanded());
        assert_eq!(StripTab::from_id("proceso"), Some(StripTab::Process));
    }
}
