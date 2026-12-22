//! Fin de un arrastre sobre el plano: mover la selección (con ajuste a otros equipos) o cambiar
//! el tamaño con el asa. Se pega a bordes y centros de otros equipos y a las guías del dibujo. Mientras dura, la vista pide el desplazamiento para dibujarlo.

use brew_core::{EditCommand, ElementId, PositionMm, SizeMm};

use super::snap::{Snap, snap};
use super::{Gesture, PlantWindow};
use crate::scale;

/// Menos que esto, en píxeles, es un clic y no un arrastre.
const DRAG_SLOP_PX: f32 = 3.0;
/// Distancia, en píxeles de pantalla, a la que un borde se pega al de otro equipo.
const SNAP_PX: f32 = 8.0;

impl PlantWindow {
    /// Desplazamiento crudo del puntero, en mm.
    fn raw_offset(&self, start: (f32, f32), now: (f32, f32)) -> (f64, f64) {
        let zoom = self.viewport.zoom;
        (
            scale::px_to_mm(now.0 - start.0, zoom),
            scale::px_to_mm(now.1 - start.1, zoom),
        )
    }

    /// Ajuste a otros equipos del arrastre de `id` en curso, si lo hay.
    pub fn drag_snap(&self) -> Option<(ElementId, (f64, f64), Snap)> {
        let Gesture::Dragging { id, start, now } = &self.gesture else {
            return None;
        };
        let Ok(plant) = &self.plant else { return None };
        let (dx, dy) = self.raw_offset(*start, *now);
        let moving = self.selection();
        let e = plant.project.equipment(id)?;
        // Las guías del dibujo cuentan como rectángulos sin ancho, lejos en el otro eje.
        let far = 1e12;
        let guides = plant.project.drawing.guides.iter().map(|g| {
            if g.vertical {
                (g.at_mm, far, 0.0, 0.0)
            } else {
                (far, g.at_mm, 0.0, 0.0)
            }
        });
        let others: Vec<_> = plant
            .project
            .equipment
            .iter()
            .filter(|o| !moving.contains(&o.id) && !o.style.hidden)
            .map(|o| (o.position.x, o.position.y, o.size.width, o.size.height))
            .chain(guides.filter(|_| self.pid.show_guides))
            .collect();
        let rect = (
            e.position.x + dx,
            e.position.y + dy,
            e.size.width,
            e.size.height,
        );
        let s = snap(rect, &others, scale::px_to_mm(SNAP_PX, self.viewport.zoom));
        Some((id.clone(), (dx + s.dx, dy + s.dy), s))
    }

    /// Desplazamiento en mm que hay que dibujar mientras se arrastra `id` (o la selección).
    pub fn drag_offset_mm(&self, id: &ElementId) -> (f64, f64) {
        match self.drag_snap() {
            Some((_, offset, _)) if self.selection().contains(id) => offset,
            _ => (0.0, 0.0),
        }
    }

    /// Tamaño que hay que dibujar mientras se arrastra el asa de `id`.
    pub fn resize_preview(&self, id: &ElementId, size: SizeMm) -> SizeMm {
        match &self.gesture {
            Gesture::Resizing { id: r, start, now } if r == id => {
                let (dw, dh) = self.raw_offset(*start, *now);
                SizeMm {
                    width: (size.width + dw).max(1.0),
                    height: (size.height + dh).max(1.0),
                }
            }
            _ => size,
        }
    }

    pub fn drag_end(&mut self) {
        if let Gesture::Waypoint {
            connection, index, ..
        } = &self.gesture
        {
            let (c, i) = (connection.clone(), *index);
            self.end_waypoint(c, i);
            return;
        }
        let gesture = std::mem::replace(&mut self.gesture, Gesture::Idle);
        let (start, now) = match &gesture {
            Gesture::Dragging { start, now, .. } | Gesture::Resizing { start, now, .. } => {
                (*start, *now)
            }
            other => {
                self.gesture = other.clone();
                return;
            }
        };
        if (now.0 - start.0).abs().max((now.1 - start.1).abs()) < DRAG_SLOP_PX {
            return;
        }
        let Ok(plant) = &self.plant else { return };
        match gesture {
            Gesture::Resizing { id, .. } => {
                let Some(size) = plant.project.equipment(&id).map(|e| e.size) else {
                    return;
                };
                let size = self.resize_preview_from(start, now, size);
                self.edit(EditCommand::ResizeEquipment {
                    equipment_id: id,
                    size,
                });
            }
            dragging => {
                self.gesture = dragging;
                let snapped = self.drag_snap();
                self.gesture = Gesture::Idle;
                let Some((_, (dx, dy), s)) = snapped else {
                    return;
                };
                let exact = s.vertical.is_some() || s.horizontal.is_some();
                let (anchors, note) = self.anchors_after_move((dx, dy));
                let mut commands: Vec<EditCommand> = self
                    .selection()
                    .iter()
                    .filter_map(|id| plant.project.equipment(id))
                    .map(|e| {
                        let to = PositionMm {
                            x: e.position.x + dx,
                            y: e.position.y + dy,
                        };
                        // Pegado a otro equipo: posición exacta; si no, a la cuadrícula.
                        if exact {
                            EditCommand::SetFrame {
                                equipment_id: e.id.clone(),
                                position: to,
                                size: e.size,
                            }
                        } else {
                            EditCommand::MoveEquipment {
                                equipment_id: e.id.clone(),
                                to,
                            }
                        }
                    })
                    .collect();
                commands.extend(anchors);
                if !commands.is_empty() {
                    self.edit(EditCommand::Batch {
                        label: "Mover".into(),
                        commands,
                    });
                    if self.status.is_none() {
                        self.status = note;
                    }
                }
            }
        }
    }

    fn resize_preview_from(&self, start: (f32, f32), now: (f32, f32), size: SizeMm) -> SizeMm {
        let (dw, dh) = self.raw_offset(start, now);
        SizeMm {
            width: (size.width + dw).max(1.0),
            height: (size.height + dh).max(1.0),
        }
    }
}
