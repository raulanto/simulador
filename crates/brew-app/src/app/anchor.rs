//! Anclar con el ratón: al soltar una resistencia, un extractor o un difusor sobre un
//! recipiente queda anclado a él (en el mismo paso de deshacer que el movimiento), y mientras
//! se arrastra el recipiente de destino se resalta como un imán.

use brew_core::equipment::anchor::host_under;
use brew_core::{EditCommand, ElementId, Equipment, PositionMm};

use super::{Gesture, PlantWindow};

/// `e` movido `(dx, dy)` mm.
fn moved(e: &Equipment, (dx, dy): (f64, f64)) -> Equipment {
    let mut m = e.clone();
    m.position = PositionMm {
        x: e.position.x + dx,
        y: e.position.y + dy,
    };
    m
}

impl PlantWindow {
    /// El recipiente al que se anclaría lo que se arrastra, para resaltarlo.
    pub fn drag_host(&self) -> Option<ElementId> {
        if !matches!(self.gesture, Gesture::Dragging { .. }) {
            return None;
        }
        let (_, offset, _) = self.drag_snap()?;
        let Ok(plant) = &self.plant else { return None };
        let p = &plant.project;
        self.selection()
            .iter()
            .filter_map(|id| p.equipment(id))
            .find_map(|e| host_under(p, &moved(e, offset)))
    }

    /// Órdenes para anclar lo movido que quedó sobre otro recipiente, y el aviso.
    pub(super) fn anchors_after_move(
        &self,
        offset: (f64, f64),
    ) -> (Vec<EditCommand>, Option<String>) {
        let Ok(plant) = &self.plant else {
            return (Vec::new(), None);
        };
        let p = &plant.project;
        let mut notes = Vec::new();
        let commands = self
            .selection()
            .iter()
            .filter_map(|id| p.equipment(id))
            .filter_map(|e| {
                let host = host_under(p, &moved(e, offset))?;
                // Si el anfitrión también se mueve, se queda como estaba.
                if e.mounted_on.as_ref() == Some(&host) || self.selection().contains(&host) {
                    return None;
                }
                let tag = p.equipment(&host).map_or(host.0.clone(), |h| h.tag.clone());
                notes.push(format!("{} anclado a {tag}", e.tag));
                Some(EditCommand::Anchor {
                    equipment_id: e.id.clone(),
                    host: Some(host),
                })
            })
            .collect();
        let note = (!notes.is_empty()).then(|| format!("{} (Ctrl+Z deshace)", notes.join(", ")));
        (commands, note)
    }
}
