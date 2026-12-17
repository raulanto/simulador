use super::Edit;

/// Pilas de deshacer y rehacer. Un cambio nuevo vacía la de rehacer.
#[derive(Debug, Clone, Default)]
pub struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

/// Cambios que se recuerdan; los más viejos se olvidan.
const LIMIT: usize = 200;

impl History {
    pub(crate) fn record(&mut self, edit: Edit) {
        if self.undo.len() == LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(edit);
        self.redo.clear();
    }

    /// El cambio a aplicar para deshacer el último.
    pub(crate) fn undo(&mut self) -> Option<Edit> {
        let edit = self.undo.pop()?;
        let inverse = edit.inverse();
        self.redo.push(edit);
        Some(inverse)
    }

    /// El cambio a aplicar para rehacer el último deshecho.
    pub(crate) fn redo(&mut self) -> Option<Edit> {
        let edit = self.redo.pop()?;
        self.undo.push(edit.clone());
        Some(edit)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}
