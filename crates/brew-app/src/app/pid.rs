//! El plano como P&ID: herramientas para dibujar áreas (rectángulo o polígono) y anotaciones
//! (texto, llamada, cota, nube), guías desde las reglas, capas del dibujo, aislar un área,
//! encuadrar un área y buscar un tag. Lo que queda se guarda por comandos con deshacer.

use brew_core::drawing::{Annotation, AnnotationKind, Area, Guide};
use brew_core::{EditCommand, ElementId, Equipment, Plant, PositionMm};
use ely_gpui_component::canvas::{Frame, Viewport};
use gpui::Context;

use super::{PlantWindow, Tool};
use crate::scale;

pub const SEARCH: &str = "pid-buscar";
/// Alto de la regla, en px, donde soltar una guía la quita.
const RULER_HIT: f32 = 22.0;

/// Da el foco al campo del editor en sitio, si hay uno abierto.
pub fn focus_inline(
    this: &gpui::Entity<PlantWindow>,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) {
    let w = this.read(cx);
    let key = match w.pid.editing {
        Some(Inline::Note(_)) => super::pid_form::MARK_TEXT,
        Some(Inline::Area(_)) => super::pid_form::AREA_NAME,
        None => return,
    };
    if let Some(f) = w.form.field(key) {
        let handle = f.read(cx).focus().clone();
        window.focus(&handle, cx);
    }
}

pub fn pid_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [(SEARCH, "Buscar tag: TK-101, TT-201…")].into_iter()
}

/// Lo que el plano P&ID recuerda mientras se trabaja (no se guarda en el proyecto).
pub struct PidState {
    /// Puntos ya marcados con la herramienta en curso, en mm.
    pub draw: Vec<PositionMm>,
    /// Dónde está el puntero, en mm, para la vista previa del trazo.
    pub hover: Option<PositionMm>,
    /// Origen de la capa del plano en la ventana, en px (para pasar el puntero a mm).
    pub origin: std::rc::Rc<std::cell::Cell<(f32, f32)>>,
    pub show_areas: bool,
    pub show_signals: bool,
    pub show_notes: bool,
    pub show_guides: bool,
    /// Solo se ve esta área (y lo que contiene).
    pub isolate: Option<ElementId>,
    /// Guía que se arrastra: índice y posición en curso, en mm.
    pub guide_drag: Option<(usize, f64)>,
    /// Si el puntero quedó sobre la regla al arrastrar la guía (entonces se quita).
    pub on_ruler: bool,
    /// Capas por tipo: tuberías, sensores en tubería, equipos, lecturas en vivo y hoja.
    pub show_pipes: bool,
    pub show_pipe_sensors: bool,
    pub show_equipment: bool,
    pub show_readings: bool,
    pub show_sheet: bool,
    /// Texto que se edita en el lienzo.
    pub editing: Option<Inline>,
    /// Capas por tipo bloqueadas: un bit por fila de `views::layer_kinds`. Se ven pero no
    /// se eligen, no se arrastran ni se editan desde el plano.
    pub locked: u16,
    /// Arrastre que empezó en una regla: si es vertical y dónde, en px. Solo al soltar lejos
    /// de donde empezó se pone la guía (un clic suelto en la regla no hace nada).
    pub ruler_press: Option<(bool, (f32, f32))>,
    /// Capa «Rutas» (ADR 0015) y el nodo del que sale el próximo segmento con la herramienta.
    pub show_routes: bool,
    pub route_from: Option<ElementId>,
}

impl PidState {
    /// Si la capa `kind` (`layer_kinds::L_*`) está bloqueada.
    pub fn locked(&self, kind: usize) -> bool {
        self.locked & (1 << kind) != 0
    }
}

/// Lo que se edita en sitio sobre el plano.
#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    Note(ElementId),
    Area(ElementId),
}

impl Default for PidState {
    fn default() -> Self {
        Self {
            draw: Vec::new(),
            hover: None,
            origin: Default::default(),
            show_areas: true,
            show_signals: true,
            show_notes: true,
            show_guides: true,
            isolate: None,
            guide_drag: None,
            on_ruler: false,
            show_pipes: true,
            show_pipe_sensors: true,
            show_equipment: true,
            show_readings: true,
            show_sheet: true,
            editing: None,
            locked: 0,
            ruler_press: None,
            show_routes: true,
            route_from: None,
        }
    }
}

/// Si la herramienta dibuja sobre el plano (y la capa de captura debe tomar los clics).
pub fn draws(tool: Tool) -> bool {
    matches!(
        tool,
        Tool::Area | Tool::Polygon | Tool::Annotate(_) | Tool::Place(_) | Tool::Route
    )
}

impl PlantWindow {
    /// El punto de la ventana (px) en mm del plano.
    pub fn to_plan_mm(&self, (x, y): (f32, f32)) -> PositionMm {
        let (ox, oy) = self.pid.origin.get();
        scale::to_mm(self.viewport.to_canvas((x - ox, y - oy)))
    }

    /// Si un equipo se dibuja: ni oculto, ni en un área oculta, ni fuera del área aislada.
    pub fn shows(&self, plant: &Plant, e: &Equipment) -> bool {
        if e.style.hidden {
            return false;
        }
        let p = &plant.project;
        let mut at = p.area_of(e);
        let mut inside = self.pid.isolate.is_none();
        for _ in 0..=p.drawing.areas.len() {
            let Some(a) = at else { break };
            if a.hidden {
                return false;
            }
            inside |= self.pid.isolate.as_ref() == Some(&a.id);
            at = a.parent.as_ref().and_then(|id| p.drawing.area(id));
        }
        inside
    }

    pub(super) fn snapped(&self, p: PositionMm) -> PositionMm {
        self.plant
            .as_ref()
            .map_or(p, |plant| plant.grid().snap_position(p))
    }

    pub fn pid_hover(&mut self, at: (f32, f32)) {
        self.pid.hover = Some(self.snapped(self.to_plan_mm(at)));
    }

    /// Un clic con una herramienta de dibujo; doble clic cierra el polígono.
    pub fn pid_click(&mut self, at: (f32, f32), double: bool, cx: &mut Context<Self>) {
        let p = self.snapped(self.to_plan_mm(at));
        if !double || self.tool != Tool::Polygon {
            self.pid.draw.push(p);
        }
        let n = self.pid.draw.len();
        match self.tool {
            Tool::Area if n >= 2 => self.finish_area(cx),
            Tool::Polygon if double && n >= 3 => self.finish_area(cx),
            Tool::Annotate(kind) if n >= kind.points() => self.finish_note(kind, cx),
            Tool::Place(key) => self.place_symbol(key, cx),
            Tool::Route => self.route_click(at, p),
            _ => {}
        }
    }

    /// Enter cierra el polígono en curso.
    pub fn pid_finish(&mut self, cx: &mut Context<Self>) {
        if self.tool == Tool::Polygon && self.pid.draw.len() >= 3 {
            self.finish_area(cx);
        }
    }

    /// Abre el panel lateral del dibujo (áreas, señales, anotaciones).
    pub fn open_drawing_panel(&mut self) {
        self.side = super::Side::Drawing;
        self.show_side = true;
    }

    /// Con la herramienta Señal: el primer clic es el origen, el segundo el destino.
    pub fn signal_pick(&mut self, id: ElementId) {
        self.open_drawing_panel();
        match self.form.pid.signal_from.clone() {
            None => {
                self.form.pid.signal_from = Some(id);
                self.status = Some("Señal: ahora clic en el destino (Esc cancela)".into());
            }
            Some(from) if from == id => {}
            Some(_) => {
                self.form.pid.signal_to = Some(id);
                self.status = None;
                self.add_signal();
                self.form.pid.signal_from = None;
                self.form.pid.signal_to = None;
            }
        }
    }

    /// Soltar el botón sobre otro instrumento o equipo con una señal empezada la termina
    /// (arrastrar del origen al destino); `true` si la trazó.
    pub fn signal_release(&mut self, id: ElementId) -> bool {
        let started = self.form.pid.signal_from.as_ref();
        if self.tool != Tool::Signal || started.is_none() || started == Some(&id) {
            return false;
        }
        self.signal_pick(id);
        true
    }

    /// Doble clic en una anotación o en la etiqueta de un área: editar su texto ahí mismo.
    pub fn start_inline(&mut self, target: Inline, cx: &mut Context<Self>) {
        match &target {
            Inline::Note(id) => self.pick_note(Some(id.clone()), cx),
            Inline::Area(id) => self.pick_area(Some(id.clone()), cx),
        }
        self.open_drawing_panel();
        self.pid.editing = Some(target);
    }

    /// Intro en el editor en sitio o en el campo del panel: guarda con deshacer.
    pub fn commit_text(&mut self, key: &str, cx: &mut Context<Self>) {
        let editing = self.pid.editing.take();
        match key {
            super::pid_form::MARK_TEXT => self.save_note(cx),
            super::pid_form::AREA_NAME
                if editing.is_some() || self.form.pid.area_draft.is_some() =>
            {
                self.save_area(cx)
            }
            _ => {}
        }
    }

    pub fn pid_cancel(&mut self) {
        self.pid.draw.clear();
        self.pid.editing = None;
        self.form.pid.signal_from = None;
        self.form.pid.signal_to = None;
        self.pid.guide_drag = None;
    }

    fn finish_area(&mut self, cx: &mut Context<Self>) {
        let points = std::mem::take(&mut self.pid.draw);
        let Ok(plant) = &self.plant else { return };
        let d = &plant.project.drawing;
        let series = d.areas.iter().map(|a| a.series).max().unwrap_or(0) + 100;
        let code = (series..)
            .step_by(100)
            .map(|s| s.to_string())
            .find(|c| d.areas.iter().all(|a| &a.code != c))
            .unwrap_or_else(|| series.to_string());
        let id = d.next_id("area");
        let mut area = Area::rect(id.clone(), &code, "Área nueva", points[0], points[1]);
        if points.len() > 2 {
            area.points = points;
        }
        // Una área dibujada dentro de otra cuelga de ella (ISA-88).
        let (min, max) = area.bounds();
        let mid = PositionMm {
            x: (min.x + max.x) / 2.0,
            y: (min.y + max.y) / 2.0,
        };
        area.parent = plant.project.area_at(mid).map(|a| a.id.clone());
        self.edit(EditCommand::SetArea {
            area: Box::new(area),
        });
        if self.status.is_none() {
            // Recién dibujada: se elige y se escribe su nombre ahí mismo.
            self.start_inline(Inline::Area(id), cx);
        }
    }

    fn finish_note(&mut self, kind: AnnotationKind, cx: &mut Context<Self>) {
        let points = std::mem::take(&mut self.pid.draw);
        let Ok(plant) = &self.plant else { return };
        let id = plant.project.drawing.next_id("nota");
        let text = match kind {
            AnnotationKind::Text => "Texto",
            AnnotationKind::Callout => "Ver nota 1",
            AnnotationKind::Dimension => "",
            AnnotationKind::Cloud => plant.project.drawing.sheet.revision(),
        }
        .to_string();
        self.edit(EditCommand::SetAnnotation {
            annotation: Box::new(Annotation {
                id: id.clone(),
                kind,
                points,
                text,
                symbol: None,
            }),
        });
        if self.status.is_none() {
            if kind == AnnotationKind::Dimension {
                self.pick_note(Some(id), cx);
                self.open_drawing_panel();
            } else {
                self.start_inline(Inline::Note(id), cx);
            }
        }
    }

    /// Clic en la regla de arriba (vertical) o de la izquierda (horizontal): una guía nueva.
    /// Suelta el arrastre que empezó en una regla: pone la guía si se movió. Devuelve si había
    /// uno.
    pub fn ruler_release(&mut self, at: (f32, f32)) -> bool {
        let Some((vertical, start)) = self.pid.ruler_press.take() else {
            return false;
        };
        if dragged(start, at) {
            self.add_guide(vertical, at);
        }
        true
    }

    pub fn add_guide(&mut self, vertical: bool, at: (f32, f32)) {
        let Ok(plant) = &self.plant else { return };
        let p = self.snapped(self.to_plan_mm(at));
        let mut guides = plant.project.drawing.guides.clone();
        guides.push(Guide {
            vertical,
            at_mm: if vertical { p.x } else { p.y },
        });
        self.edit(EditCommand::SetGuides { guides });
    }

    /// Mueve la guía que se arrastra; `false` si no hay ninguna.
    pub fn drag_guide(&mut self, at: (f32, f32)) -> bool {
        let Some((i, _)) = self.pid.guide_drag else {
            return false;
        };
        let Ok(plant) = &self.plant else { return false };
        let vertical = plant
            .project
            .drawing
            .guides
            .get(i)
            .is_some_and(|g| g.vertical);
        let p = self.snapped(self.to_plan_mm(at));
        let (ox, oy) = self.pid.origin.get();
        self.pid.on_ruler = if vertical {
            at.1 - oy < RULER_HIT
        } else {
            at.0 - ox < RULER_HIT
        };
        self.pid.guide_drag = Some((i, if vertical { p.x } else { p.y }));
        true
    }

    pub fn end_guide_drag(&mut self) {
        let remove = std::mem::take(&mut self.pid.on_ruler);
        self.drop_guide(remove);
    }

    /// Suelta la guía arrastrada; sobre la regla se quita.
    fn drop_guide(&mut self, remove: bool) {
        let Some((i, at)) = self.pid.guide_drag.take() else {
            return;
        };
        let Ok(plant) = &self.plant else { return };
        let mut guides = plant.project.drawing.guides.clone();
        if remove {
            if i < guides.len() {
                guides.remove(i);
            }
        } else if let Some(g) = guides.get_mut(i) {
            g.at_mm = at;
        }
        self.edit(EditCommand::SetGuides { guides });
    }

    pub fn fit_mm(&mut self, min: PositionMm, max: PositionMm) {
        let (x, y) = scale::to_canvas(min);
        let frame = Frame::new(x, y, scale::len(max.x - min.x), scale::len(max.y - min.y));
        self.viewport = Viewport::fitting(frame, self.canvas_size.get(), 48.0);
    }

    pub fn zoom_to_area(&mut self, id: &ElementId) {
        let Ok(plant) = &self.plant else { return };
        if let Some((min, max)) = plant.project.drawing.area(id).map(Area::bounds) {
            self.fit_mm(min, max);
        }
    }

    /// Centra el plano en el equipo o el instrumento de ese tag y lo elige.
    pub fn find_tag(&mut self, cx: &mut Context<Self>) {
        let text = self.form.text(SEARCH, cx).trim().to_uppercase();
        let Ok(plant) = &self.plant else { return };
        let p = &plant.project;
        let hit = p
            .equipment
            .iter()
            .find(|e| e.tag.to_uppercase() == text)
            .or_else(|| {
                let s = p.sensors.iter().find(|s| s.tag.to_uppercase() == text)?;
                p.equipment(&s.equipment_id)
            })
            .or_else(|| {
                p.equipment
                    .iter()
                    .find(|e| e.tag.to_uppercase().contains(&text))
            });
        let Some(e) = hit.filter(|_| !text.is_empty()).cloned() else {
            self.status = Some(format!("No hay un tag «{text}» en el plano"));
            return;
        };
        let pad = 400.0;
        self.fit_mm(
            PositionMm {
                x: e.position.x - pad,
                y: e.position.y - pad,
            },
            PositionMm {
                x: e.position.x + e.size.width + pad,
                y: e.position.y + e.size.height + pad,
            },
        );
        self.selected = Some(e.id.clone());
        self.picked.clear();
        self.form.sheet = None;
        self.status = Some(format!("{} encontrado", e.tag));
    }

    /// Cambia un área guardada con `f` (ocultar, bloquear), con deshacer.
    pub fn change_area(&mut self, id: &ElementId, f: impl FnOnce(&mut Area)) {
        let Ok(plant) = &self.plant else { return };
        let Some(mut a) = plant.project.drawing.area(id).cloned() else {
            return;
        };
        f(&mut a);
        self.edit(EditCommand::SetArea { area: Box::new(a) });
    }
}

/// Si el puntero se movió lo bastante para contar como arrastre y no como clic, en px.
pub fn dragged((x0, y0): (f32, f32), (x1, y1): (f32, f32)) -> bool {
    (x1 - x0).hypot(y1 - y0) > 4.0
}

#[cfg(test)]
mod ruler_tests {
    use super::dragged;

    #[test]
    fn a_click_on_the_ruler_is_not_a_drag() {
        assert!(!dragged((10.0, 5.0), (12.0, 7.0)));
        assert!(dragged((10.0, 5.0), (10.0, 40.0)));
    }
}
