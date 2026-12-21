//! Secuencias desde la ventana principal y el editor de diagrama: elegir, crear, duplicar,
//! renombrar, borrar y cambiar pasos. Todo pasa por `EditCommand` (se puede deshacer).

use brew_core::{EditCommand, ElementId, Sequence};
use gpui::{AppContext, Bounds, Context, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use super::PlantWindow;
use super::sequence_window::SequenceWindow;

impl PlantWindow {
    pub fn pick_sequence(&mut self, id: ElementId) {
        self.sequence = Some(id);
    }

    /// La secuencia elegida en el panel, o la primera del proyecto.
    pub fn current_sequence(&self) -> Option<&Sequence> {
        let plant = self.plant.as_ref().ok()?;
        let chosen = self
            .sequence
            .as_ref()
            .and_then(|id| plant.project.sequence(id));
        chosen.or_else(|| plant.project.sequences.first())
    }

    /// Cambia la secuencia `id` con `f` y la guarda. La lista vieja pasa a grafo antes de
    /// cambiarla, para que sus pasos tengan id y lugar en el diagrama.
    pub fn change_sequence(&mut self, id: &ElementId, f: impl FnOnce(&mut Sequence)) {
        let Ok(plant) = &self.plant else { return };
        let Some(sequence) = plant.project.sequence(id).cloned() else {
            return;
        };
        let mut sequence = sequence.into_graph();
        f(&mut sequence);
        self.edit(EditCommand::SetSequence { sequence });
    }

    fn free_sequence_id(&self) -> ElementId {
        let Ok(plant) = &self.plant else {
            return ElementId::new("sq-001");
        };
        (1..)
            .map(|n| ElementId::new(format!("sq-{n:03}")))
            .find(|id| plant.project.sequence(id).is_none())
            .unwrap_or_default()
    }

    pub fn new_sequence(&mut self) -> ElementId {
        let id = self.free_sequence_id();
        let n =
            id.0.trim_start_matches("sq-")
                .trim_start_matches('0')
                .to_string();
        let sequence = Sequence {
            id: id.clone(),
            name: format!("Secuencia {n}"),
            steps: Vec::new(),
            start: None,
        };
        self.sequence = Some(id.clone());
        self.edit(EditCommand::SetSequence { sequence });
        id
    }

    pub fn duplicate_sequence(&mut self, id: &ElementId) -> Option<ElementId> {
        let plant = self.plant.as_ref().ok()?;
        let mut copy = plant.project.sequence(id)?.clone().into_graph();
        copy.id = self.free_sequence_id();
        copy.name = format!("{} (copia)", copy.name);
        let new = copy.id.clone();
        self.sequence = Some(new.clone());
        self.edit(EditCommand::SetSequence { sequence: copy });
        Some(new)
    }

    pub fn rename_sequence(&mut self, id: &ElementId, name: String) {
        let name = name.trim().to_string();
        if name.is_empty() {
            self.status = Some("El nombre de la secuencia no puede quedar vacío.".into());
            return;
        }
        self.change_sequence(id, |s| s.name = name);
    }

    pub fn remove_sequence(&mut self, id: &ElementId) {
        self.edit(EditCommand::RemoveSequence {
            sequence_id: id.clone(),
        });
        if self.sequence.as_ref() == Some(id) {
            self.sequence = None;
        }
    }

    /// Abre el editor de diagrama (o lo trae al frente) en la secuencia `id`.
    pub fn open_sequence_editor(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let id = id.or_else(|| self.current_sequence().map(|s| s.id.clone()));
        if let Some(editor) = self.editor {
            let shown = editor.update(cx, |w, window, cx| {
                if id.is_some() {
                    w.show(id.clone());
                }
                window.activate_window();
                cx.notify();
            });
            if shown.is_ok() {
                return;
            }
        }
        let main = cx.entity();
        let bounds = Bounds::centered(None, size(px(1400.0), px(860.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Editor de secuencias".into()),
                // Como la principal: la barra la dibuja `TitleBar` (`SequenceWindow::render`).
                appears_transparent: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        let opening = cx.open_window(options, |window, cx| {
            cx.new(|cx| SequenceWindow::new(main, id, window, cx))
        });
        cx.spawn(async move |this, cx| {
            let opened = opening.await;
            let _ = this.update(cx, |w, cx| {
                match opened {
                    Ok(handle) => w.editor = Some(handle),
                    Err(e) => w.status = Some(format!("No se pudo abrir el editor: {e}")),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
