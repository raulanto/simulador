//! Bitácora general. La de un elemento es esta misma filtrada por `source_id`.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::event::{Event, EventKind, Severity, UserId};
use crate::id::ElementId;

/// Bitácora general: solo crece, en orden de emisión.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Log {
    events: Vec<Event>,
}

/// Datos de un evento antes de recibir su número de orden.
pub struct NewEvent {
    pub source_id: ElementId,
    pub user_id: Option<UserId>,
    pub sim_time_s: f64,
    pub wall_time: Timestamp,
    pub severity: Severity,
    pub kind: EventKind,
}

impl Log {
    pub(crate) fn push(&mut self, e: NewEvent) -> &Event {
        let seq = self.events.len() as u64;
        self.events.push(Event {
            seq,
            source_id: e.source_id,
            user_id: e.user_id,
            sim_time_s: e.sim_time_s,
            wall_time: e.wall_time,
            severity: e.severity,
            kind: e.kind,
        });
        &self.events[self.events.len() - 1]
    }

    pub fn all(&self) -> &[Event] {
        &self.events
    }

    /// Bitácora de un elemento.
    pub fn for_source<'a>(&'a self, id: &'a ElementId) -> impl Iterator<Item = &'a Event> {
        self.events.iter().filter(move |e| &e.source_id == id)
    }

    pub fn at_least(&self, severity: Severity) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(move |e| e.severity >= severity)
    }
}
