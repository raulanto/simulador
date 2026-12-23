//! Formas del diagrama de flujo (ISO 5807) y de los módulos estilo Arena, en px de vista para
//! que escalen con el zoom. Ely solo trae rectángulo, rombo y terminal, así que el contorno de
//! cada clase se pinta aquí con `PathBuilder`; Ely sigue dibujando las flechas.

use brew_core::StepKind;
use ely_gpui_component::primitives::IconName;
use gpui::{Bounds, Hsla, PathBuilder, Pixels, Window, point, px};

type Pt = (f32, f32);

/// Contorno cerrado y trazos de adorno (barras, tapa del cilindro), en px de vista.
pub struct Figure {
    pub body: Vec<Pt>,
    pub marks: Vec<Vec<Pt>>,
}

/// Puntos de un arco de elipse con centro `c` y radios `r`, de `a0` a `a1` (radianes).
fn arc(c: Pt, r: Pt, a0: f32, a1: f32) -> impl Iterator<Item = Pt> {
    const N: usize = 16;
    (0..=N).map(move |k| {
        let a = a0 + (a1 - a0) * k as f32 / N as f32;
        (c.0 + r.0 * a.cos(), c.1 + r.1 * a.sin())
    })
}

/// Forma de `kind` (`None`: Inicio y Fin) en el rectángulo `x, y, w, h`.
pub fn figure(kind: Option<StepKind>, x: f32, y: f32, w: f32, h: f32) -> Figure {
    use StepKind::*;
    use std::f32::consts::{FRAC_PI_2, PI};
    let (r, b) = (x + w, y + h);
    let rect = vec![(x, y), (r, y), (r, b), (x, b)];
    let mut marks = Vec::new();
    let body = match kind {
        // Terminal: un óvalo alargado.
        None => {
            let rad = h / 2.0;
            arc((r - rad, y + rad), (rad, rad), -FRAC_PI_2, FRAC_PI_2)
                .chain(arc(
                    (x + rad, y + rad),
                    (rad, rad),
                    FRAC_PI_2,
                    3.0 * FRAC_PI_2,
                ))
                .collect()
        }
        Some(Process | Module) => rect,
        // Transport: flecha (pentágono que apunta hacia donde va).
        Some(Transport) => {
            let tip = (h * 0.35).min(w * 0.3);
            vec![(x, y), (r - tip, y), (r, y + h / 2.0), (r - tip, b), (x, b)]
        }
        Some(Decision | Decide | Authorization) => {
            vec![
                (x + w / 2.0, y),
                (r, y + h / 2.0),
                (x + w / 2.0, b),
                (x, y + h / 2.0),
            ]
        }
        Some(Data) => {
            let s = w * 0.14;
            vec![(x + s, y), (r, y), (r - s, b), (x, b)]
        }
        Some(ManualInput) => vec![(x, y + h * 0.3), (r, y), (r, b), (x, b)],
        Some(Document) => {
            let wave = (0..=24).map(|k| {
                let t = k as f32 / 24.0;
                (r - w * t, b - h * 0.12 + h * 0.1 * (t * 2.0 * PI).sin())
            });
            [(x, y), (r, y)].into_iter().chain(wave).collect()
        }
        Some(Predefined) => {
            let inset = (w * 0.07).max(6.0);
            marks.push(vec![(x + inset, y), (x + inset, b)]);
            marks.push(vec![(r - inset, y), (r - inset, b)]);
            rect
        }
        Some(Delay) => {
            let rad = h / 2.0;
            [(x, y)]
                .into_iter()
                .chain(arc((r - rad, y + rad), (rad, rad), -FRAC_PI_2, FRAC_PI_2))
                .chain([(x, b)])
                .collect()
        }
        Some(Preparation) => {
            let s = w * 0.12;
            vec![
                (x + s, y),
                (r - s, y),
                (r, y + h / 2.0),
                (r - s, b),
                (x + s, b),
                (x, y + h / 2.0),
            ]
        }
        Some(Storage) => {
            let e = h * 0.14;
            let c = x + w / 2.0;
            marks.push(arc((c, y + e), (w / 2.0, e), 0.0, PI).collect());
            [(x, y + e), (x, b - e)]
                .into_iter()
                .chain(arc((c, b - e), (w / 2.0, e), PI, 0.0))
                .chain([(r, y + e)])
                .chain(arc((c, y + e), (w / 2.0, e), 0.0, -PI))
                .collect()
        }
        Some(Connector) => arc(
            (x + w / 2.0, y + h / 2.0),
            (w / 2.0, h / 2.0),
            0.0,
            2.0 * PI,
        )
        .collect(),
        Some(OffPage) => vec![
            (x, y),
            (r, y),
            (r, y + h * 0.62),
            (x + w / 2.0, b),
            (x, y + h * 0.62),
        ],
        Some(Create) => vec![
            (x, y),
            (r - w * 0.16, y),
            (r, y + h / 2.0),
            (r - w * 0.16, b),
            (x, b),
        ],
        Some(Dispose) => vec![
            (x + w * 0.16, y),
            (r, y),
            (r, b),
            (x + w * 0.16, b),
            (x, y + h / 2.0),
        ],
        Some(Assign) => {
            let c = h * 0.3;
            vec![(x, y), (r - c, y), (r, y + c), (r, b), (x, b)]
        }
        Some(Record) => {
            let c = h * 0.25;
            vec![
                (x, y),
                (r, y),
                (r, b - c),
                (r - c, b),
                (x + c, b),
                (x, b - c),
            ]
        }
        Some(Batch) => vec![(x, y), (r, y + h * 0.2), (r, b - h * 0.2), (x, b)],
        Some(Separate) => vec![(x, y + h * 0.2), (r, y), (r, b), (x, b - h * 0.2)],
    };
    Figure { body, marks }
}

/// Tamaño del nodo en px de diagrama.
pub fn size(kind: Option<StepKind>) -> (f32, f32) {
    use StepKind::*;
    match kind {
        None => (140.0, 48.0),
        Some(Connector) => (64.0, 64.0),
        Some(OffPage) => (150.0, 80.0),
        Some(Decision | Decide | Authorization) => (220.0, 120.0),
        Some(Storage | Document) => (210.0, 86.0),
        Some(_) => (210.0, 76.0),
    }
}

/// Icono de la clase: lo lleva el nodo y su botón en la paleta.
pub fn icon(kind: StepKind) -> IconName {
    use StepKind::*;
    match kind {
        Process => IconName::Square,
        Decision => IconName::GitBranch,
        Authorization => IconName::Lock,
        Data => IconName::Gauge,
        ManualInput => IconName::Keyboard,
        Document => IconName::FileText,
        Predefined => IconName::Workflow,
        Delay => IconName::Hourglass,
        Preparation => IconName::SlidersHorizontal,
        Storage => IconName::Database,
        Connector => IconName::CircleDot,
        OffPage => IconName::ExternalLink,
        Create => IconName::Package,
        Module => IconName::Wrench,
        Decide => IconName::GitBranch,
        Assign => IconName::Tag,
        Record => IconName::ChartColumn,
        Batch => IconName::GitMerge,
        Separate => IconName::Layers,
        Dispose => IconName::LogOut,
        Transport => IconName::Map,
    }
}

/// Para qué sirve cada clase; lo muestra la leyenda.
pub fn meaning(kind: StepKind) -> &'static str {
    use StepKind::*;
    match kind {
        Process => "Acciona equipos y espera su condición",
        Decision => "Pregunta una vez: sale por Sí o por No",
        Authorization => "Decisión con candado: espera a un supervisor",
        Data => "Lectura de sensor: espera el valor",
        ManualInput => "El operador captura datos y continúa",
        Document => "Deja un registro en la bitácora",
        Predefined => "Ejecuta otra secuencia y vuelve",
        Delay => "Espera un tiempo",
        Preparation => "Fija consignas antes del proceso",
        Storage => "Almacén: dictamina o comprueba existencias",
        Connector => "Une flechas",
        OffPage => "El proceso sigue en otro diagrama",
        Create => "Llegan lotes de material del proveedor",
        Module => "Usa un recurso; las entidades hacen cola",
        Decide => "Por probabilidad o por condición",
        Assign => "Pone atributos a la entidad",
        Record => "Cuenta para los KPIs",
        Batch => "Junta entidades y reserva la receta",
        Separate => "Divide una entidad en varias",
        Dispose => "Salida: consumida, rechazada o devuelta",
        Transport => "Pide un viaje a la flota y espera que llegue",
    }
}

/// Color de la clase entre los tonos de figura del tema (no es un color de estado).
pub fn hue(kind: Option<StepKind>) -> usize {
    use StepKind::*;
    match kind {
        None => 5,
        Some(Process | Module | Preparation) => 0,
        Some(Decision | Decide | Authorization) => 2,
        Some(Data | ManualInput | Assign) => 7,
        Some(Delay | Record | Document) => 3,
        Some(Predefined | Batch | Separate) => 4,
        Some(Storage | Create | Dispose | Transport) => 1,
        Some(Connector | OffPage) => 6,
    }
}

/// Pinta la figura: fondo opaco (tapa la de Ely), lavado del tono y contorno.
pub fn paint(
    fig: &Figure,
    at: Bounds<Pixels>,
    bg: Hsla,
    ink: Hsla,
    width: f32,
    window: &mut Window,
) {
    let p = |(x, y): Pt| point(at.origin.x + px(x), at.origin.y + px(y));
    let fill = |color: Hsla, window: &mut Window| {
        let mut path = PathBuilder::fill();
        path.move_to(p(fig.body[0]));
        for q in &fig.body[1..] {
            path.line_to(p(*q));
        }
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    };
    if fig.body.len() < 3 {
        return;
    }
    fill(bg, window);
    fill(ink.alpha(0.16), window);
    let mut line = PathBuilder::stroke(px(width));
    line.move_to(p(fig.body[0]));
    for q in &fig.body[1..] {
        line.line_to(p(*q));
    }
    line.close();
    for m in &fig.marks {
        if let Some(first) = m.first() {
            line.move_to(p(*first));
            for q in &m[1..] {
                line.line_to(p(*q));
            }
        }
    }
    if let Ok(path) = line.build() {
        window.paint_path(path, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_closed_figure_inside_its_box() {
        for k in StepKind::all().map(Some).chain([None]) {
            let (w, h) = size(k);
            let f = figure(k, 10.0, 20.0, w, h);
            assert!(f.body.len() >= 3, "{k:?}");
            let inside = f
                .body
                .iter()
                .chain(f.marks.iter().flatten())
                .all(|(x, y)| (9.9..=10.1 + w).contains(x) && (19.9..=20.1 + h).contains(y));
            assert!(inside, "{k:?}");
        }
    }
}
