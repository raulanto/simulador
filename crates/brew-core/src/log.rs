//! Bitácora general. La de un elemento es esta misma filtrada por `source_id`.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::event::{Event, EventKind, Severity, UserId};
use crate::id::ElementId;

/// Bitácora general en orden de emisión. Solo crece, salvo que quien la guarda en otro lado
/// (la base) pida olvidar lo viejo con `forget_before`: `seq` sigue contando igual.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Log {
    events: Vec<Event>,
    /// Número del próximo evento.
    #[serde(default)]
    next: u64,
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
        let seq = self.next;
        self.next += 1;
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

    /// Los eventos en memoria (todos, si nadie pidió olvidar).
    pub fn all(&self) -> &[Event] {
        &self.events
    }

    /// Número que llevará el próximo evento.
    pub fn next_seq(&self) -> u64 {
        self.next
    }

    /// Número del evento más viejo en memoria (0 si no se ha olvidado nada).
    pub fn first_seq(&self) -> u64 {
        self.events.first().map_or(self.next, |e| e.seq)
    }

    /// Los eventos en memoria desde `seq` (incluido).
    pub fn since(&self, seq: u64) -> &[Event] {
        &self.events[self.events.partition_point(|e| e.seq < seq)..]
    }

    pub fn get(&self, seq: u64) -> Option<&Event> {
        self.since(seq).first().filter(|e| e.seq == seq)
    }

    /// Olvida los eventos anteriores a `seq`, pero deja siempre los `keep` más nuevos.
    /// Devuelve cuántos olvidó.
    pub fn forget_before(&mut self, seq: u64, keep: usize) -> usize {
        let older = self.events.partition_point(|e| e.seq < seq);
        let n = older.min(self.events.len().saturating_sub(keep));
        self.events.drain(..n);
        n
    }

    /// Bitácora de un elemento.
    pub fn for_source<'a>(&'a self, id: &'a ElementId) -> impl Iterator<Item = &'a Event> {
        self.events.iter().filter(move |e| &e.source_id == id)
    }

    pub fn at_least(&self, severity: Severity) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(move |e| e.severity >= severity)
    }
}
