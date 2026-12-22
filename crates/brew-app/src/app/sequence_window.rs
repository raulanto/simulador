//! Ventana del editor de secuencias. No guarda una copia de la planta: lee la de la ventana
//! principal (`main`) y le manda los comandos, así que lo que pasa en una se ve en la otra.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use brew_core::{Command, ElementId, Plant, Sequence, Step};
use ely_gpui_component::canvas::{Frame, Viewport};
use ely_gpui_component::forms::{InputEvent, TextInput};
use gpui::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, Keystroke,
    ParentElement, Render, Styled, Subscription, Window,
};

use super::PlantWindow;
pub use super::sequence_diagram::{Branch, FlowGesture};
use crate::views::flow::{self, layout};

pub struct SequenceWindow {
    pub main: Entity<PlantWindow>,
    pub focus: FocusHandle,
    pub sequence: Option<ElementId>,
    /// Nodo elegido (id de paso).
    pub node: Option<ElementId>,
    pub viewport: Viewport,
    pub canvas_size: Rc<Cell<(f32, f32)>>,
    /// Esquina del diagrama en la ventana, para dibujar el cable que se arrastra.
    pub canvas_origin: Rc<Cell<(f32, f32)>>,
    /// Secuencia y tamaño de la vista con que se encajó; cambia cualquiera y se vuelve a encajar.
    fitted: Option<(ElementId, (f32, f32))>,
    pub show_map: bool,
    /// La paleta explica cada forma.
    pub show_legend: bool,
    pub gesture: FlowGesture,
    /// «Forzar paso» o «Saltar aquí» pedido; el segundo clic confirma.
    pub confirm: Option<crate::views::flow::steps::RunConfirm>,
    /// Por dónde va cada entidad, para animarla por la flecha.
    pub trails: RefCell<crate::views::flow::Trails>,
    pub name: Entity<TextInput>,
    pub label: Entity<TextInput>,
    pub note: Entity<TextInput>,
    synced: Option<(Option<ElementId>, Option<ElementId>)>,
    _subs: Vec<Subscription>,
}

impl SequenceWindow {
    pub fn new(
        main: Entity<PlantWindow>,
        sequence: Option<ElementId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let field = |hint: &'static str, window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| TextInput::new(window, cx).placeholder(hint))
        };
        let name = field("Nombre de la secuencia", window, cx);
        let label = field("Texto del nodo", window, cx);
        let note = field("Nota (opcional)", window, cx);
        // Enter o salir del campo guarda.
        let commit = |which: u8| {
            move |w: &mut Self,
                  input: Entity<TextInput>,
                  ev: &InputEvent,
                  cx: &mut Context<Self>| {
                if matches!(ev, InputEvent::Submit | InputEvent::Blur) {
                    let text = input.read(cx).text().to_string();
                    w.commit_text(which, text, cx);
                }
            }
        };
        let subs = vec![
            cx.observe(&main, |_, _, cx| cx.notify()),
            cx.subscribe(&name, commit(0)),
            cx.subscribe(&label, commit(1)),
            cx.subscribe(&note, commit(2)),
        ];
        Self {
            main,
            focus,
            sequence,
            node: None,
            viewport: Viewport::new(0.0, 0.0, 1.0),
            canvas_size: Rc::default(),
            canvas_origin: Rc::default(),
            fitted: None,
            show_map: true,
            show_legend: true,
            gesture: FlowGesture::Idle,
            confirm: None,
            trails: RefCell::default(),
            name,
            label,
            note,
            synced: None,
            _subs: subs,
        }
    }

    /// Muestra la secuencia `id` (al abrir el editor desde la otra ventana o la consola).
    pub fn show(&mut self, id: Option<ElementId>) {
        if id != self.sequence {
            self.sequence = id;
            self.node = None;
        }
    }

    /// La secuencia mostrada, o la primera.
    pub fn current<'a>(&self, plant: &'a Plant) -> Option<&'a Sequence> {
        let chosen = self
            .sequence
            .as_ref()
            .and_then(|id| plant.project.sequence(id));
        chosen.or_else(|| plant.project.sequences.first())
    }

    /// ¿La secuencia mostrada está en marcha? Entonces no se edita.
    pub fn locked(plant: &Plant, seq: &Sequence) -> bool {
        plant
            .run()
            .is_some_and(|r| r.sequence_id == seq.id && !r.status.is_over())
    }

    /// Lleva un comando a la planta y repinta las dos ventanas.
    pub fn run(&mut self, command: Command, cx: &mut Context<Self>) {
        self.main.update(cx, |w, cx| {
            w.run(command);
            cx.notify();
        });
    }

    /// Cambia la secuencia mostrada con `f` (un `SetSequence`, que se puede deshacer).
    pub fn change(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Sequence) + 'static) {
        let Some(id) = self.sequence_id(cx) else {
            return;
        };
        self.main.update(cx, |w, cx| {
            w.change_sequence(&id, f);
            cx.notify();
        });
    }

    /// Cambia el paso `id` de la secuencia mostrada.
    pub fn change_step(
        &mut self,
        id: ElementId,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Step) + 'static,
    ) {
        self.change(cx, move |s| {
            if let Some(i) = s.index_of(&id) {
                f(&mut s.steps[i]);
            }
        });
    }

    fn sequence_id(&self, cx: &Context<Self>) -> Option<ElementId> {
        let main = self.main.read(cx);
        let plant = main.plant.as_ref().ok()?;
        self.current(plant).map(|s| s.id.clone())
    }

    fn commit_text(&mut self, which: u8, text: String, cx: &mut Context<Self>) {
        match (which, self.node.clone()) {
            (0, _) => {
                let Some(id) = self.sequence_id(cx) else {
                    return;
                };
                let same = self
                    .main
                    .read(cx)
                    .plant
                    .as_ref()
                    .ok()
                    .and_then(|p| p.project.sequence(&id))
                    .is_some_and(|s| s.name == text.trim());
                if !same {
                    self.main.update(cx, |w, cx| {
                        w.rename_sequence(&id, text);
                        cx.notify();
                    });
                }
            }
            (1, Some(node)) => self.change_step(node, cx, move |s| {
                if !text.trim().is_empty() {
                    s.label = text.trim().to_string();
                }
            }),
            (2, Some(node)) => {
                self.change_step(node, cx, move |s| s.note = text.trim().to_string())
            }
            _ => {}
        }
    }

    /// Pone en los campos de texto lo de la secuencia y el nodo elegidos, si cambiaron.
    fn sync_fields(&mut self, cx: &mut Context<Self>) {
        let main = self.main.read(cx);
        let Ok(plant) = &main.plant else { return };
        let Some(seq) = self.current(plant) else {
            return;
        };
        let key = (Some(seq.id.clone()), self.node.clone());
        if self.synced.as_ref() == Some(&key) {
            return;
        }
        let name = seq.name.clone();
        let step = self
            .node
            .as_ref()
            .and_then(|n| seq.index_of(n))
            .map(|i| &seq.steps[i]);
        let (label, note) = step.map_or((String::new(), String::new()), |s| {
            (s.label.clone(), s.note.clone())
        });
        self.synced = Some(key);
        self.name.update(cx, |f, cx| f.set_text(name, cx));
        self.label.update(cx, |f, cx| f.set_text(label, cx));
        self.note.update(cx, |f, cx| f.set_text(note, cx));
    }

    /// Encaja el diagrama al mostrar cada secuencia y cuando cambia el tamaño de la vista.
    fn fit_once(&mut self, cx: &Context<Self>) {
        let size = self.canvas_size.get();
        if size.0 <= 0.0 {
            return;
        }
        let main = self.main.read(cx);
        let Ok(plant) = &main.plant else { return };
        let Some(seq) = self.current(plant) else {
            return;
        };
        let key = (seq.id.clone(), size);
        if self.fitted.as_ref() == Some(&key) {
            return;
        }
        let frames: Vec<Frame> = layout::nodes(seq).iter().map(|n| n.frame).collect();
        self.viewport = layout::fit(&frames, size);
        self.fitted = Some(key);
    }

    pub fn fit(&mut self) {
        self.fitted = None;
    }

    /// Atajos: Supr borra el nodo, Ctrl+Z / Ctrl+Y deshacen y rehacen, Esc suelta la elección.
    fn key(&mut self, k: &Keystroke, cx: &mut Context<Self>) -> bool {
        let ctrl = k.modifiers.control || k.modifiers.platform;
        match (ctrl, k.key.as_str()) {
            (false, "delete") => self.remove_node(cx),
            (false, "escape") => {
                self.node = None;
                self.gesture = FlowGesture::Idle;
            }
            (true, "z") => self.run(Command::Undo, cx),
            (true, "y") => self.run(Command::Redo, cx),
            _ => return false,
        }
        true
    }
}

impl Render for SequenceWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_fields(cx);
        self.fit_once(cx);
        let (keys, focus) = (cx.entity(), self.focus.clone());
        gpui::div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                ely_gpui_component::shell::TitleBar::new("barra-titulo-secuencias")
                    .child(crate::views::app_icon(16.0))
                    .title("Editor de secuencias"),
            )
            .on_key_down(move |ev: &gpui::KeyDownEvent, window, cx| {
                if !focus.is_focused(window) {
                    return;
                }
                keys.update(cx, |w, cx| {
                    if w.key(&ev.keystroke, cx) {
                        cx.stop_propagation();
                        cx.notify();
                    }
                })
            })
            .child(
                gpui::div()
                    .flex_1()
                    .min_h_0()
                    .child(flow::editor(self, cx.entity(), cx)),
            )
    }
}
