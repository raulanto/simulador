//! Bitácora general con el `EventStream` de Ely.

use brew_core::Plant;
use ely_gpui_component::dashboard::{EventStream, StreamEvent};
use gpui::IntoElement;
use jiff::Timestamp;

use crate::theme::severity_tone;

pub fn event_log(plant: &Plant) -> impl IntoElement {
    let all = plant.log().all();
    let events: Vec<StreamEvent> = all
        .iter()
        .map(|e| StreamEvent {
            key: e.seq.to_string().into(),
            kind: e.severity.label().into(),
            text: e.message().into(),
            tone: severity_tone(e.severity),
            at: e.wall_time,
        })
        .collect();
    let now = all.last().map_or(Timestamp::UNIX_EPOCH, |e| e.wall_time);
    EventStream::new("bitacora", events, now)
}
