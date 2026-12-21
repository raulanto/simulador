//! Edición del recorrido de una tubería desde el plano y el inspector: arrastrar un quiebre
//! (ajusta a la cuadrícula al soltar), agregar uno en la mitad del tramo más largo, quitarlo o
//! volver al codo. Cada cambio es un `SetPipeSpec`, con su evento y deshacer.

use brew_core::piping::{PipeSpec, route};
use brew_core::{EditCommand, ElementId, PositionMm};

use super::{Gesture, PlantWindow};
use crate::scale;

impl PlantWindow {
    pub fn press_waypoint(&mut self, connection: ElementId, index: usize, at: (f32, f32)) {
        self.selected_pipe = Some(connection.clone());
        self.gesture = Gesture::Waypoint {
            connection,
            index,
            start: at,
            now: at,
        };
    }

    /// Desplazamiento en mm del quiebre que se arrastra.
    pub fn waypoint_offset(&self, connection: &ElementId, index: usize) -> (f64, f64) {
        match &self.gesture {
            Gesture::Waypoint {
                connection: c,
                index: i,
                start,
                now,
            } if c == connection && *i == index => {
                let zoom = self.viewport.zoom;
                (
                    scale::px_to_mm(now.0 - start.0, zoom),
                    scale::px_to_mm(now.1 - start.1, zoom),
                )
            }
            _ => (0.0, 0.0),
        }
    }

    fn change_route(&mut self, id: &ElementId, f: impl FnOnce(&mut PipeSpec, &[PositionMm])) {
        let Ok(plant) = &self.plant else { return };
        let Some(c) = plant.project.connections.iter().find(|c| &c.id == id) else {
            return;
        };
        let Some(mut spec) = c.spec.clone() else {
            self.status =
                Some("La línea no tiene especificación: ábrela y guárdala primero.".into());
            return;
        };
        let points = route::points(&plant.project, c).unwrap_or_default();
        f(&mut spec, &points);
        self.edit(EditCommand::SetPipeSpec {
            connection_id: id.clone(),
            spec: Box::new(spec),
        });
    }

    /// Termina el arrastre de un quiebre.
    pub(super) fn end_waypoint(&mut self, connection: ElementId, index: usize) {
        let (dx, dy) = self.waypoint_offset(&connection, index);
        self.gesture = Gesture::Idle;
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        let grid = self.plant.as_ref().map(|p| p.grid()).ok();
        self.change_route(&connection, |s, _| {
            if let Some(p) = s.waypoints.get_mut(index) {
                let moved = PositionMm {
                    x: p.x + dx,
                    y: p.y + dy,
                };
                *p = grid.map_or(moved, |g| g.snap_position(moved));
            }
        });
    }

    /// Agrega un quiebre en la mitad del tramo más largo; en codo, primero fija los del codo.
    pub fn add_waypoint(&mut self, id: ElementId) {
        self.change_route(&id, |s, points| {
            let inner: Vec<PositionMm> = points[1..points.len().saturating_sub(1).max(1)].to_vec();
            if s.waypoints.is_empty() {
                s.waypoints = inner;
            }
            let all = points;
            let Some((at, _)) = all.windows(2).enumerate().max_by(|(_, a), (_, b)| {
                let l = |w: &[PositionMm]| (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
                l(a).total_cmp(&l(b))
            }) else {
                return;
            };
            let mid = PositionMm {
                x: (all[at].x + all[at + 1].x) / 2.0,
                y: (all[at].y + all[at + 1].y) / 2.0,
            };
            // El tramo `at` va del punto `at` al `at + 1`; entre los quiebres es la posición `at`.
            let index = at.min(s.waypoints.len());
            s.waypoints.insert(index, mid);
        });
    }

    pub fn remove_waypoint(&mut self, id: ElementId, index: usize) {
        self.change_route(&id, |s, _| {
            if index < s.waypoints.len() {
                s.waypoints.remove(index);
            }
        });
    }

    /// Recorrido automático que esquiva los demás equipos (`piping::autoroute`).
    pub fn reroute(&mut self, id: ElementId) {
        let Ok(plant) = &self.plant else { return };
        let found = plant
            .project
            .connections
            .iter()
            .find(|c| c.id == id)
            .map(|c| brew_core::piping::autoroute::reroute(&plant.project, c));
        match found {
            Some(Some(points)) => self.change_route(&id, |s, _| s.waypoints = points),
            Some(None) => {
                self.status = Some("No encontré un recorrido libre: agrega quiebres a mano".into())
            }
            None => {}
        }
    }

    /// Quita los quiebres: la línea vuelve al codo.
    pub fn straighten(&mut self, id: ElementId) {
        self.change_route(&id, |s, _| s.waypoints.clear());
    }
}
