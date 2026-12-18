//! Edición del diagrama en el editor de secuencias: agregar y borrar nodos, arrastrarlos (se
//! pegan a la rejilla) y conectar sus salidas «Sí» y «No» arrastrando desde el puerto.

use brew_core::{DiagramPoint, ElementId, Next, OnFail, Step, StepKind};
use gpui::Context;

use super::sequence_window::SequenceWindow;
use crate::views::flow::layout;

/// Rejilla a la que se pegan los nodos al soltarlos, en px de diagrama.
const SNAP: f64 = 20.0;
/// Movimiento mínimo para que un clic cuente como arrastre, en px de pantalla.
const SLOP: f32 = 3.0;

/// Salida de un nodo: «Sí» (siguiente) o «No» (si falla o la decisión no se cumple).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Branch {
    Yes,
    No,
}

#[derive(Clone, PartialEq, Debug)]
pub enum FlowGesture {
    Idle,
    Moving {
        id: ElementId,
        start: (f32, f32),
        now: (f32, f32),
    },
    Wiring {
        from: ElementId,
        branch: Branch,
        now: (f32, f32),
    },
}

impl SequenceWindow {
    /// Agrega un nodo después del elegido (o al final de la cadena) y lo elige.
    pub fn add_node(&mut self, kind: StepKind, cx: &mut Context<Self>) {
        let after = self.node.clone();
        self.change(cx, move |s| {
            let id = s.free_step_id();
            let mut step = Step::new(id.0.clone(), kind, kind.label());
            let from = after
                .and_then(|a| s.index_of(&a))
                .or_else(|| s.steps.iter().rposition(|p| p.next == Next::End));
            let below = |i: usize| {
                s.steps[i].at.map(|p| DiagramPoint {
                    x: p.x,
                    y: p.y + layout::ROW,
                })
            };
            step.at = from.and_then(below).or(Some(DiagramPoint {
                x: 0.0,
                y: layout::ROW * (s.steps.len() + 1) as f64,
            }));
            match from {
                Some(i) => {
                    step.next = std::mem::replace(&mut s.steps[i].next, Next::To(id.clone()))
                }
                None => {
                    step.next = Next::End;
                    if s.start.is_none() {
                        s.start = Some(id.clone());
                    }
                }
            }
            step.params = crate::views::flow::arena::defaults(kind);
            if kind == StepKind::Authorization {
                step.on_fail = OnFail::Stop;
            }
            s.steps.push(step);
        });
        if self.main.read(cx).status.is_none() {
            self.node = self.newest_node(cx);
        }
    }

    fn newest_node(&self, cx: &Context<Self>) -> Option<ElementId> {
        let main = self.main.read(cx);
        let plant = main.plant.as_ref().ok()?;
        self.current(plant)?.steps.last().map(|s| s.id.clone())
    }

    pub fn remove_node(&mut self, cx: &mut Context<Self>) {
        let Some(node) = self.node.take() else { return };
        self.change(cx, move |s| s.remove_step(&node));
    }

    pub fn press_node(&mut self, id: ElementId, at: (f32, f32)) {
        self.node = Some(id.clone());
        self.gesture = FlowGesture::Moving {
            id,
            start: at,
            now: at,
        };
    }

    pub fn press_port(&mut self, from: ElementId, branch: Branch, at: (f32, f32)) {
        self.node = Some(from.clone());
        self.gesture = FlowGesture::Wiring {
            from,
            branch,
            now: at,
        };
    }

    /// Devuelve si hay que repintar.
    pub fn drag_to(&mut self, at: (f32, f32)) -> bool {
        match &mut self.gesture {
            FlowGesture::Moving { now, .. } | FlowGesture::Wiring { now, .. } => {
                *now = at;
                true
            }
            FlowGesture::Idle => false,
        }
    }

    /// Desplazamiento en px de diagrama del nodo que se arrastra.
    pub fn drag_offset(&self, id: &ElementId) -> (f64, f64) {
        match &self.gesture {
            FlowGesture::Moving {
                id: moving,
                start,
                now,
            } if moving == id => (
                f64::from((now.0 - start.0) / self.viewport.zoom),
                f64::from((now.1 - start.1) / self.viewport.zoom),
            ),
            _ => (0.0, 0.0),
        }
    }

    /// Suelta lo que se arrastra; `target` es el nodo bajo el puntero (`None` = vacío o «Fin»).
    pub fn release(&mut self, target: Option<ElementId>, cx: &mut Context<Self>) {
        match std::mem::replace(&mut self.gesture, FlowGesture::Idle) {
            FlowGesture::Moving { id, start, now } => {
                if (now.0 - start.0).abs().max((now.1 - start.1).abs()) < SLOP {
                    return;
                }
                let (dx, dy) = (
                    f64::from((now.0 - start.0) / self.viewport.zoom),
                    f64::from((now.1 - start.1) / self.viewport.zoom),
                );
                self.change_step(id, cx, move |s| {
                    let p = s.at.unwrap_or(DiagramPoint { x: 0.0, y: 0.0 });
                    let snap = |v: f64| (v / SNAP).round() * SNAP;
                    s.at = Some(DiagramPoint {
                        x: snap(p.x + dx),
                        y: snap(p.y + dy),
                    });
                });
            }
            FlowGesture::Wiring { from, branch, .. } => {
                if target.as_ref() == Some(&from) {
                    return;
                }
                self.change_step(from, cx, move |s| match branch {
                    Branch::Yes => s.next = target.map_or(Next::End, Next::To),
                    Branch::No => {
                        s.fail_to = target;
                        if s.kind != StepKind::Decision {
                            s.on_fail = OnFail::Goto;
                        }
                    }
                });
            }
            FlowGesture::Idle => {}
        }
    }
}
