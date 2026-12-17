//! Cambios reversibles del plano. Cada comando de edición se convierte en un `Edit`,
//! que sabe aplicarse, invertirse y describirse como evento.

mod history;
mod plan;

pub use history::History;
pub(crate) use plan::plan;

use crate::connection::Connection;
use crate::equipment::Equipment;
use crate::event::EventKind;
use crate::id::ElementId;
use crate::project::Project;
use crate::sensor::Sensor;
use crate::sequence::Sequence;
use crate::units::{PositionMm, SizeMm};

/// Un equipo con lo que cuelga de él, y dónde estaba cada cosa, para poder restituirlo igual.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub index: usize,
    pub equipment: Equipment,
    pub sensors: Vec<(usize, Sensor)>,
    pub connections: Vec<(usize, Connection)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    Add(Placed),
    Remove(Placed),
    Move {
        id: ElementId,
        from: PositionMm,
        to: PositionMm,
    },
    Resize {
        id: ElementId,
        from: SizeMm,
        to: SizeMm,
    },
    Connect {
        index: usize,
        connection: Connection,
    },
    Disconnect {
        index: usize,
        connection: Connection,
    },
    /// Crear (`before` vacío), reemplazar o borrar (`after` vacío) una secuencia.
    Sequence {
        index: usize,
        before: Option<Sequence>,
        after: Option<Sequence>,
    },
}

fn insert_at<T>(v: &mut Vec<T>, index: usize, item: T) {
    v.insert(index.min(v.len()), item);
}

impl Edit {
    pub fn inverse(&self) -> Edit {
        match self.clone() {
            Self::Add(p) => Self::Remove(p),
            Self::Remove(p) => Self::Add(p),
            Self::Move { id, from, to } => Self::Move {
                id,
                from: to,
                to: from,
            },
            Self::Resize { id, from, to } => Self::Resize {
                id,
                from: to,
                to: from,
            },
            Self::Connect { index, connection } => Self::Disconnect { index, connection },
            Self::Disconnect { index, connection } => Self::Connect { index, connection },
            Self::Sequence {
                index,
                before,
                after,
            } => Self::Sequence {
                index,
                before: after,
                after: before,
            },
        }
    }

    /// Aplica el cambio. Ya fue validado al planearlo.
    pub(crate) fn apply(&self, project: &mut Project) {
        match self {
            Self::Add(p) => {
                insert_at(&mut project.equipment, p.index, p.equipment.clone());
                for (i, s) in &p.sensors {
                    insert_at(&mut project.sensors, *i, s.clone());
                }
                for (i, c) in &p.connections {
                    insert_at(&mut project.connections, *i, c.clone());
                }
            }
            Self::Remove(p) => {
                let id = &p.equipment.id;
                project.connections.retain(|c| !touches(c, id));
                project.sensors.retain(|s| &s.equipment_id != id);
                project.equipment.retain(|e| &e.id != id);
            }
            Self::Move { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.position = *to;
                }
            }
            Self::Resize { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.size = *to;
                }
            }
            Self::Connect { index, connection } => {
                insert_at(&mut project.connections, *index, connection.clone());
            }
            Self::Disconnect { connection, .. } => {
                project.connections.retain(|c| c.id != connection.id);
            }
            Self::Sequence {
                index,
                before,
                after,
            } => {
                if let Some(id) = before.as_ref().or(after.as_ref()).map(|s| &s.id) {
                    project.sequences.retain(|s| &s.id != id);
                }
                if let Some(s) = after {
                    insert_at(&mut project.sequences, *index, s.clone());
                }
            }
        }
    }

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
        }
    }
}

pub(crate) fn touches(c: &Connection, id: &ElementId) -> bool {
    &c.from.element_id == id || &c.to.element_id == id
}
