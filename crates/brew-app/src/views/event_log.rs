//! Bitácora con el `EventStream` de Ely: la general o la de un elemento.

use brew_core::Event;
use ely_gpui_component::dashboard::{EventStream, StreamEvent};
use gpui::IntoElement;
use jiff::Timestamp;

use crate::theme::severity_tone;

pub fn event_log<'a>(
    id: &'static str,
    events: impl Iterator<Item = &'a Event>,
) -> impl IntoElement {
    let events: Vec<StreamEvent> = events
        .map(|e| StreamEvent {
            key: e.seq.to_string().into(),
            kind: e.severity.label().into(),
            text: e.message().into(),
            tone: severity_tone(e.severity),
            at: e.wall_time,
        })
        .collect();
    let now = events
        .iter()
        .map(|e| e.at)
        .max()
        .unwrap_or(Timestamp::UNIX_EPOCH);
    EventStream::new(id, events, now)
}
