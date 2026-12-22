//! Estadísticas de la corrida estilo Arena: al salir cada entidad (por tipo), y en cada paso de
//! tiempo el trabajo en proceso, la cola y el uso de cada recurso. `reset_stats` borra lo medido
//! (fin del calentamiento) sin tocar las entidades.

use super::{NodeStats, SequenceRun};
use crate::stats::TimeStat;

/// Tipo de una entidad sin Create.
pub const PLAIN_ENTITY: &str = "Entidad";

impl SequenceRun {
    /// La entidad de referencia sale del sistema.
    pub(crate) fn exit(&mut self) {
        let e = &self.entity;
        let kind = if e.kind.is_empty() {
            PLAIN_ENTITY.to_string()
        } else {
            e.kind.clone()
        };
        let (lead, queue, by_class) = ((self.time_s - e.born_s).max(0.0), e.queue_s, e.by_class);
        self.entity_stats
            .entry(kind)
            .or_default()
            .exit(lead, queue, &by_class);
    }

    /// Al final de cada paso de tiempo, con lo que hay en el sistema.
    pub(crate) fn sample(&mut self, dt_s: f64) {
        let wip = self.entities().count() as f64;
        self.wip.add(wip, dt_s);
        let n = self.stats.len();
        for i in 0..n {
            let (busy, queued) = self.at(i);
            let s = &mut self.stats[i];
            s.queue.add(f64::from(queued), dt_s);
            s.busy.add(f64::from(busy), dt_s);
        }
    }

    /// Borra lo medido hasta ahora; las entidades siguen donde están y su reloj empieza aquí.
    pub fn reset_stats(&mut self) {
        let now = self.time_s;
        for s in &mut self.stats {
            *s = NodeStats::default();
        }
        self.entity_stats.clear();
        self.wip = TimeStat::default();
        self.since_s = now;
        let reset = |e: &mut super::Entity| {
            e.born_s = now;
            e.queue_s = 0.0;
            e.queue_here_s = 0.0;
            e.by_class = [0.0; 5];
        };
        reset(&mut self.entity);
        for t in &mut self.others {
            reset(&mut t.entity);
        }
    }

    /// Segundos medidos (desde el calentamiento).
    pub fn measured_s(&self) -> f64 {
        (self.time_s - self.since_s).max(0.0)
    }
}
