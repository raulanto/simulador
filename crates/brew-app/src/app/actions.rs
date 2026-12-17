//! Lo que hacen los gestos y botones. Toda modificación del proyecto pasa por un `Command`.

use brew_core::{
    Command, EditCommand, ElementId, EquipmentKind, PortRef, PositionMm, SizeMm, UserId, measure,
};
use ely_gpui_component::canvas::{Frame, Viewport};
use jiff::Timestamp;

use super::{Gesture, PlantWindow, Tool};
use crate::scale::{self, format_length};

/// Usuario de la sesión hasta que existan los roles (fase 1d).
const USER: &str = "operador";

/// Menos que esto, en píxeles, es un clic y no un arrastre.
const DRAG_SLOP_PX: f32 = 3.0;

impl PlantWindow {
    pub fn run(&mut self, command: Command) {
        let Ok(plant) = &mut self.plant else { return };
        let result = plant.execute(command, UserId(USER.into()), Timestamp::now());
        self.status = result.err().map(|e| e.to_string());
        // Lo seleccionado pudo desaparecer al quitar o deshacer.
        if let Some(id) = &self.selected
            && plant.project.equipment(id).is_none()
        {
            self.selected = None;
        }
    }

    pub fn edit(&mut self, command: EditCommand) {
        self.run(Command::Edit(command));
    }

    pub fn save(&mut self) {
        let Ok(plant) = &self.plant else { return };
        self.status = Some(match brew_store::save(&self.path, &plant.project) {
            Ok(()) => format!("Guardado en {}", self.path),
            Err(e) => format!("No se pudo guardar: {e}"),
        });
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.measure_from = None;
        self.gesture = Gesture::Idle;
    }

    pub fn press_equipment(&mut self, id: ElementId, at: (f32, f32)) {
        match self.tool {
            Tool::Measure => self.pick_for_measure(id),
            Tool::Hand => {}
            Tool::Connect => self.selected = Some(id),
            Tool::Select => {
                self.selected = Some(id.clone());
                self.gesture = Gesture::Dragging {
                    id,
                    start: at,
                    now: at,
                };
            }
        }
    }

    fn pick_for_measure(&mut self, id: ElementId) {
        let Ok(plant) = &self.plant else { return };
        let Some(first) = self.measure_from.take() else {
            self.measure_from = Some(id);
            return;
        };
        let tag = |id: &ElementId| plant.project.equipment(id).map(|e| e.tag.clone());
        self.measurement = measure(&plant.project, &first, &id)
            .zip(tag(&first).zip(tag(&id)))
            .map(|(m, (a, b))| (a, b, m));
    }

    /// Devuelve si hay que repintar.
    pub fn drag_to(&mut self, at: (f32, f32)) -> bool {
        match &mut self.gesture {
            Gesture::Dragging { now, .. } => {
                *now = at;
                true
            }
            _ => false,
        }
    }

    pub fn drag_end(&mut self) {
        let Gesture::Dragging { id, start, now } = self.gesture.clone() else {
            return;
        };
        self.gesture = Gesture::Idle;
        let (dx, dy) = (now.0 - start.0, now.1 - start.1);
        if dx.abs().max(dy.abs()) < DRAG_SLOP_PX {
            return;
        }
        let Ok(plant) = &self.plant else { return };
        let Some(from) = plant.project.equipment(&id).map(|e| e.position) else {
            return;
        };
        let zoom = self.viewport.zoom;
        let to = PositionMm {
            x: from.x + scale::px_to_mm(dx, zoom),
            y: from.y + scale::px_to_mm(dy, zoom),
        };
        self.edit(EditCommand::MoveEquipment {
            equipment_id: id,
            to,
        });
    }

    /// Desplazamiento en mm que hay que dibujar mientras se arrastra `id`.
    pub fn drag_offset_mm(&self, id: &ElementId) -> (f64, f64) {
        match &self.gesture {
            Gesture::Dragging { id: d, start, now } if d == id => {
                let zoom = self.viewport.zoom;
                (
                    scale::px_to_mm(now.0 - start.0, zoom),
                    scale::px_to_mm(now.1 - start.1, zoom),
                )
            }
            _ => (0.0, 0.0),
        }
    }

    /// Una salida empieza una conexión; una entrada la termina.
    pub fn press_port(&mut self, port: PortRef, out: bool) {
        match (out, self.gesture.clone()) {
            (true, _) => {
                self.status = Some(format!(
                    "Conectando desde {}.{}: elige una entrada",
                    port.element_id, port.port_id
                ));
                self.gesture = Gesture::Wiring { from: port };
            }
            (false, Gesture::Wiring { from }) => {
                self.gesture = Gesture::Idle;
                self.edit(EditCommand::Connect { from, to: port });
            }
            (false, _) => self.status = Some("Empieza la conexión en una salida".into()),
        }
    }

    pub fn resize_by(&mut self, id: ElementId, size: SizeMm, dw: f64, dh: f64) {
        self.edit(EditCommand::ResizeEquipment {
            equipment_id: id,
            size: SizeMm {
                width: size.width + dw,
                height: size.height + dh,
            },
        });
    }

    /// Agrega un equipo del catálogo en el centro de lo que se ve.
    pub fn add_from_catalog(&mut self, kind: EquipmentKind) {
        let (w, h) = self.canvas_size.get();
        let position = scale::to_mm(self.viewport.to_canvas((w / 2.0, h / 2.0)));
        self.edit(EditCommand::AddEquipment { kind, position });
        if let Ok(plant) = &self.plant {
            self.selected = plant.project.equipment.last().map(|e| e.id.clone());
        }
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        let (w, h) = self.canvas_size.get();
        let factor = zoom / self.viewport.zoom;
        self.viewport = self.viewport.zoomed(factor, (w / 2.0, h / 2.0));
    }

    /// Encuadra todos los equipos.
    pub fn fit(&mut self) {
        let Ok(plant) = &self.plant else { return };
        let frames = plant.project.equipment.iter().map(|e| {
            let (x, y) = scale::to_canvas(e.position);
            Frame::new(x, y, scale::len(e.size.width), scale::len(e.size.height))
        });
        let Some(all) = frames.reduce(|a, b| a.union(&b)) else {
            return;
        };
        self.viewport = Viewport::fitting(all, self.canvas_size.get(), 48.0);
    }

    pub fn measurement_text(&self) -> Option<String> {
        if let Some(first) = &self.measure_from {
            return Some(format!("Medir: elige el segundo equipo (desde {first})"));
        }
        self.measurement.as_ref().map(|(a, b, m)| {
            format!(
                "{a} ↔ {b}: {} entre centros, {} libres",
                format_length(m.center_mm),
                format_length(m.gap_mm)
            )
        })
    }
}
