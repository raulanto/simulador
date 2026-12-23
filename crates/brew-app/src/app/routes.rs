//! Herramienta «Rutas» del plano (ADR 0015): un clic pone un nodo (o elige el que está debajo)
//! y lo une con el anterior por un segmento; todo con `SetTransport` y deshacer.

use brew_core::transport::{Node, Segment, Transport};
use brew_core::{ElementId, PositionMm};

use super::PlantWindow;
use crate::views::transport_fresh;

/// Qué tan cerca de un nodo cuenta como clic sobre él, en px.
const HIT: f32 = 12.0;

impl PlantWindow {
    pub fn route_click(&mut self, at: (f32, f32), p: PositionMm) {
        self.pid.draw.clear();
        let Ok(plant) = &self.plant else { return };
        let t = &plant.project.transport;
        let (ox, oy) = self.pid.origin.get();
        let hit = t
            .nodes
            .iter()
            .map(|n| {
                let (x, y) = self.viewport.to_view(crate::scale::to_canvas(PositionMm {
                    x: n.x_mm,
                    y: n.y_mm,
                }));
                (n.id.clone(), (x + ox - at.0).hypot(y + oy - at.1))
            })
            .filter(|(_, d)| *d <= HIT)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id);
        let from = self.pid.route_from.clone();
        let new_id = transport_fresh("n", |k| t.node(&ElementId::new(k)).is_some());
        let here = hit.clone().unwrap_or_else(|| new_id.clone());
        if hit.is_some() && from.as_ref().is_none_or(|f| f == &here) {
            self.pid.route_from = Some(here);
            self.status = Some("Rutas: clic en otro punto para unirlo; Esc termina".into());
            return;
        }
        self.doc_edit::<Transport>(|t| {
            if hit.is_none() {
                t.nodes.push(Node {
                    id: new_id.clone(),
                    name: new_id.0.clone(),
                    x_mm: p.x,
                    y_mm: p.y,
                });
            }
            if let Some(f) = &from {
                let exists = t
                    .segments
                    .iter()
                    .any(|s| (&s.from == f && s.to == here) || (s.from == here && &s.to == f));
                if f != &here && !exists {
                    let id = transport_fresh("s", |k| t.segments.iter().any(|s| s.id.0 == k));
                    t.segments.push(Segment {
                        id,
                        from: f.clone(),
                        to: here.clone(),
                        one_way: false,
                        single_lane: false,
                        length_m: None,
                    });
                }
            }
        });
        self.pid.route_from = Some(here);
        self.status = Some("Rutas: clic en otro punto para unirlo; Esc termina".into());
    }
}
