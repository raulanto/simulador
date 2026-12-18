//! Del grafo de pasos al dibujo: un nodo por paso más «Inicio» y «Fin», sus marcos en px de
//! diagrama y las flechas «Sí» y «No». No depende de la ventana; lo usan el diagrama y el encaje.

use brew_core::{ElementId, Next, OnFail, Sequence, StepKind};
use ely_gpui_component::canvas::{Frame, Link, Step, StepKind as Shape, Viewport};

pub use brew_core::sequence::ROW;

pub const START: &str = "__inicio";
pub const END: &str = "__fin";

pub struct Node {
    pub key: String,
    /// Índice del paso; `None` en «Inicio» y «Fin».
    pub step: Option<usize>,
    pub frame: Frame,
    pub shape: Step,
}

/// Marco centrado en `x` con el borde de arriba en `y`.
fn frame_at(x: f64, y: f64, kind: Option<StepKind>) -> Frame {
    let (w, h) = super::shapes::size(kind);
    Frame::new(x as f32 - w / 2.0, y as f32, w, h)
}

/// Nodos del diagrama; `offset` desplaza el que se está arrastrando.
pub fn nodes(seq: &Sequence) -> Vec<Node> {
    nodes_with(seq, |_| (0.0, 0.0))
}

pub fn nodes_with(seq: &Sequence, offset: impl Fn(&ElementId) -> (f64, f64)) -> Vec<Node> {
    let at = |i: usize| {
        let s = &seq.steps[i];
        let p = s.at.map_or((0.0, ROW * (i + 1) as f64), |p| (p.x, p.y));
        let (dx, dy) = offset(&s.id);
        (p.0 + dx, p.1 + dy)
    };
    let points: Vec<(f64, f64)> = (0..seq.steps.len()).map(at).collect();
    let first = seq.start_index().map_or((0.0, ROW), |i| points[i]);
    let bottom = points.iter().map(|p| p.1).fold(0.0, f64::max);
    let terminal = |key: &str, text: &str, x: f64, y: f64| Node {
        key: key.into(),
        step: None,
        frame: frame_at(x, y, None),
        shape: Step::new(
            key.to_string(),
            Shape::Terminal,
            text.to_string(),
            frame_at(x, y, None),
        ),
    };
    let mut out = vec![terminal(START, "Inicio", first.0, first.1 - ROW * 0.7)];
    for (i, s) in seq.steps.iter().enumerate() {
        let (x, y) = points[i];
        let frame = frame_at(x, y, Some(s.kind));
        // Ely engancha las flechas al rombo por sus vértices; las demás, al rectángulo.
        let shape = if s.kind.branches() || s.kind == StepKind::Authorization {
            Shape::Decision
        } else {
            Shape::Process
        };
        out.push(Node {
            key: s.id.0.clone(),
            step: Some(i),
            frame,
            shape: Step::new(s.id.0.clone(), shape, s.label.clone(), frame),
        });
    }
    out.push(terminal(END, "Fin", first.0, bottom + ROW));
    out
}

/// Figura de Ely de un nodo, con el color de su clase.
pub fn shape(seq: &Sequence, n: &Node) -> ely_gpui_component::canvas::Shape {
    use ely_gpui_component::canvas::{Shape as Figure, ShapeKind};
    // Texto vacío: Ely no pinta nada (la forma la pinta `shapes.rs`), pero engancha las flechas.
    let name = n.shape.text.clone();
    Figure::new(
        n.key.clone(),
        name,
        ShapeKind::Text(Default::default()),
        n.frame,
    )
    .hue(super::shapes::hue(n.step.map(|i| seq.steps[i].kind)))
}

fn key(seq: &Sequence, i: Option<usize>) -> String {
    i.map_or(END.into(), |i| seq.steps[i].id.0.clone())
}

/// Flechas: «Inicio» al primer paso, «Sí» de cada paso a su siguiente y «No» a su rama.
pub fn links(seq: &Sequence) -> Vec<Link> {
    let mut out = vec![Link::new("inicio", START, key(seq, seq.start_index()))];
    for (i, s) in seq.steps.iter().enumerate() {
        let from = s.id.0.clone();
        let yes = key(seq, seq.next_index(i));
        let decision = s.kind.branches();
        if yes != from {
            let link = Link::new(format!("{from}-si"), from.clone(), yes).elbow();
            out.push(if decision { link.label("Sí") } else { link });
        }
        if decision || s.on_fail == OnFail::Goto {
            let no = key(seq, seq.fail_index(i));
            if no != from {
                let text = if decision { "No" } else { "Si falla" };
                out.push(
                    Link::new(format!("{from}-no"), from, no)
                        .label(text)
                        .elbow(),
                );
            }
        }
    }
    out
}

/// Vista que muestra todo el diagrama, sin agrandarlo más allá del 100 %.
pub fn fit(frames: &[Frame], size: (f32, f32)) -> Viewport {
    let Some(all) = frames.iter().copied().reduce(|a, b| a.union(&b)) else {
        return Viewport::new(-size.0 / 2.0, 0.0, 1.0);
    };
    Viewport::fitting(all, size, 48.0)
}

/// Texto de lo que hace un paso si falla, para su etiqueta bajo el nodo.
pub fn on_fail_text(seq: &Sequence, i: usize) -> Option<String> {
    let s = seq.steps.get(i)?;
    // Sin tiempo máximo y deteniéndose, el nodo no falla por tiempo: no hace falta decirlo.
    if s.kind.branches() || (s.timeout_s <= 0.0 && s.on_fail == OnFail::Stop) {
        return None;
    }
    Some(match s.on_fail {
        OnFail::Retry => format!("Si falla: reintentar ×{}", s.retries),
        OnFail::Goto => return None,
        other => format!("Si falla: {}", other.label().to_lowercase()),
    })
}

/// Si el paso sigue al de abajo en la lista (archivo viejo), para avisarlo.
pub fn implicit(seq: &Sequence, i: usize) -> bool {
    seq.steps.get(i).is_some_and(|s| s.next == Next::Following)
}

#[cfg(test)]
mod tests {
    use super::*;
    use brew_core::Step as Paso;

    #[test]
    fn decision_draws_yes_and_no_and_end() {
        let mut d = Paso::new("d", StepKind::Decision, "¿?");
        d.next = Next::To(ElementId::new("a"));
        let seq = Sequence {
            id: ElementId::new("s"),
            name: "s".into(),
            steps: vec![d, Paso::new("a", StepKind::Data, "a")],
            start: None,
        }
        .into_graph();
        let keys: Vec<_> = links(&seq)
            .iter()
            .map(|l| (l.from.to_string(), l.to.to_string()))
            .collect();
        assert!(keys.contains(&("d".into(), "a".into())));
        assert!(
            keys.contains(&("d".into(), END.into())),
            "sin rama «No» va al fin"
        );
        assert_eq!(nodes(&seq).len(), 4);
    }
}
