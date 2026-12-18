//! El evento que deja cada cambio del plano.

use super::Edit;
use crate::event::EventKind;
use crate::id::ElementId;

impl Edit {
    /// Origen y tipo del evento que deja este cambio.
    pub fn event(&self) -> (ElementId, EventKind) {
        match self {
            Self::Add(p) => (
                p.equipment.id.clone(),
                EventKind::EquipmentAdded {
                    tag: p.equipment.tag.clone(),
                },
            ),
            Self::Remove(p) => (
                p.equipment.id.clone(),
                EventKind::EquipmentRemoved {
                    tag: p.equipment.tag.clone(),
                },
            ),
            Self::Move { id, from, to } => (
                id.clone(),
                EventKind::EquipmentMoved {
                    from: *from,
                    to: *to,
                },
            ),
            Self::Resize { id, from, to } => (
                id.clone(),
                EventKind::EquipmentResized {
                    from: *from,
                    to: *to,
                },
            ),
            Self::Frame { id, to, .. } => (
                id.clone(),
                EventKind::EquipmentFramed {
                    position: to.0,
                    size: to.1,
                },
            ),
            Self::Connect { connection: c, .. } => (
                c.id.clone(),
                EventKind::Connected {
                    from: c.from.clone(),
                    to: c.to.clone(),
                },
            ),
            Self::Disconnect { connection: c, .. } => (
                c.id.clone(),
                EventKind::Disconnected {
                    from: c.from.clone(),
                    to: c.to.clone(),
                },
            ),
            Self::Sequence { before, after, .. } => {
                let s = after.as_ref().or(before.as_ref());
                (
                    s.map_or_else(|| ElementId::new("secuencia"), |s| s.id.clone()),
                    EventKind::SequenceSaved {
                        name: s.map_or_else(String::new, |s| s.name.clone()),
                    },
                )
            }
            Self::Style { id, .. } => (id.clone(), EventKind::StyleChanged),
            Self::Rename { id, from, to } => (
                id.clone(),
                EventKind::Renamed {
                    from: from.clone(),
                    to: to.clone(),
                },
            ),
            Self::Constraints { id, .. } => (id.clone(), EventKind::ConstraintsChanged),
            Self::PipeStyle { id, .. } => (id.clone(), EventKind::PipeStyleChanged),
            Self::Restack { .. } => (ElementId::new("plano"), EventKind::Restacked),
            // Un lote de un solo cambio se registra como ese cambio.
            Self::Batch { edits, .. } if edits.len() == 1 => edits[0].event(),
            Self::Batch { label, edits } => (
                edits
                    .first()
                    .map_or_else(|| ElementId::new("plano"), |e| e.event().0),
                EventKind::Grouped {
                    label: label.clone(),
                    count: edits.len(),
                },
            ),
        }
    }
}
