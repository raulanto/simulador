//! El sistema receptor: guarda la última muestra de cada sensor por número de secuencia y
//! cuenta lo que llegó mal: perdidas (huecos en la secuencia), fuera de orden (más viejas que
//! la última, se descartan) y vieja (sin muestra nueva en tres periodos).

use std::collections::BTreeMap;

use brew_core::ElementId;

use crate::sample::Sample;

/// Lo que sabe el receptor de un sensor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
    pub last: Option<Sample>,
    pub received: u64,
    pub lost: u64,
    pub out_of_order: u64,
    /// Cuándo llegó la última muestra válida, en ms de simulación.
    pub arrived_ms: i64,
}

impl Track {
    /// Sin muestra nueva en más de tres periodos (y nunca antes de la primera).
    pub fn stale(&self, now_ms: i64, period_s: f64) -> bool {
        self.last.is_some() && (now_ms - self.arrived_ms) as f64 > 3_000.0 * period_s
    }

    /// Resumen para la interfaz.
    pub fn quality(&self, now_ms: i64, period_s: f64) -> String {
        let state = match &self.last {
            None => "sin datos".to_string(),
            Some(_) if self.stale(now_ms, period_s) => "vieja".to_string(),
            Some(s) => s
                .quality()
                .replace("good", "buena")
                .replace("uncertain", "dudosa")
                .replace("bad", "mala"),
        };
        format!(
            "{state} · {} recibidas · {} perdidas · {} fuera de orden",
            self.received, self.lost, self.out_of_order
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct Receiver {
    tracks: BTreeMap<ElementId, Track>,
}

impl Receiver {
    pub fn accept(&mut self, sample: Sample, now_ms: i64) {
        let t = self.tracks.entry(sample.sensor_id.clone()).or_default();
        let last_seq = t.last.as_ref().map_or(0, |s| s.seq);
        if sample.seq <= last_seq {
            t.out_of_order += 1;
            // Ya se contó como perdida al ver el hueco: llegó, pero tarde.
            t.lost = t.lost.saturating_sub(1);
            return;
        }
        t.lost += sample.seq - last_seq - 1;
        t.received += 1;
        t.arrived_ms = now_ms;
        t.last = Some(sample);
    }

    pub fn track(&self, id: &ElementId) -> Option<&Track> {
        self.tracks.get(id)
    }

    pub fn retain(&mut self, keep: impl Fn(&ElementId) -> bool) {
        self.tracks.retain(|id, _| keep(id));
    }
}
