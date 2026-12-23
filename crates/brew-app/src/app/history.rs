//! Grabar la corrida interactiva (ADR 0009). Cada paso de simulación pasa las lecturas por la
//! banda muerta y el latido, suma los agregados por minuto y hora, y anota cambios de estado de
//! los equipos y eventos nuevos (con las transiciones de alarma). Lo juntado sale en lotes al
//! escritor del historial, que escribe en su hilo. Sin base (un `.brew.json` suelto) se guarda
//! en memoria hasta que el proyecto pase a la base.

use std::collections::HashMap;

use brew_core::history::{Aggregator, HOUR_S, MINUTE_S, Reducer, band_for};
use brew_core::{ElementId, Plant, event::EventKind};
use brew_db::history::{
    Aggregate, Batch, Historian, RunEvent, RunInfo, RunKind, Sample, StateChange,
    report_with_costs_json,
};

/// Lotes que se guardan en memoria sin base; lo que pase de aquí se descarta y se avisa.
const MEMORY_BATCHES: usize = 20_000;

struct Open {
    id: String,
    start_ms: i64,
    reduce: Reducer,
    minutes: Aggregator,
    hours: Aggregator,
    states: HashMap<ElementId, &'static str>,
    seen_seq: Option<u64>,
    samples: Vec<Sample>,
    aggs: (Vec<Aggregate>, Vec<Aggregate>),
    changes: Vec<StateChange>,
    events: Vec<RunEvent>,
}

#[derive(Default)]
pub struct Recorder {
    historian: Option<Historian>,
    pub project_id: String,
    open: Option<Open>,
    /// Sin base: lo que espera a que el proyecto pase a la base.
    pub pending: Vec<Batch>,
    /// Lotes que no cupieron en memoria.
    pub dropped: usize,
    /// Grabación en pausa desde la pestaña Historial (no se guarda entre sesiones).
    pub paused: bool,
}

fn aggregate(tag: String, b: brew_core::history::Bucket, start_ms: i64) -> Aggregate {
    Aggregate {
        tag,
        t_s: b.start_s,
        ts_ms: start_ms + (b.start_s * 1000.0) as i64,
        min: b.min,
        max: b.max,
        avg: b.mean(),
        last: b.last,
        n: b.n,
    }
}

impl Recorder {
    /// Con base: abre el escritor en su hilo.
    pub fn with_base(path: Option<&std::path::Path>, project_id: &str) -> Self {
        Self {
            historian: path.and_then(|p| Historian::spawn(p).ok()),
            project_id: project_id.to_string(),
            ..Self::default()
        }
    }

    pub fn recording(&self) -> Option<&str> {
        self.open.as_ref().map(|o| o.id.as_str())
    }

    fn send(&mut self, b: Batch) {
        match &self.historian {
            Some(h) => h.send(b),
            None if self.pending.len() < MEMORY_BATCHES => self.pending.push(b),
            None => self.dropped += 1,
        }
    }

    /// Lo del paso que acaba de correr, en el tiempo simulado `t_s`.
    pub fn observe(&mut self, plant: &Plant, t_s: f64, seed: u64, start_ms: i64) {
        let h = &plant.project.settings.history;
        if !h.record || self.paused {
            return;
        }
        if self.open.is_none() {
            let id = format!("int-{start_ms}-{seed}");
            self.send(Batch::Begin(RunInfo {
                id: id.clone(),
                project_id: self.project_id.clone(),
                kind: RunKind::Interactive,
                scenario: "Interactiva".into(),
                experiment_id: None,
                experiment_run_id: None,
                replica: None,
                seed,
                started_ms: start_ms,
                engine: env!("CARGO_PKG_VERSION").into(),
                schema: plant.project.schema,
            }));
            self.open = Some(Open {
                id,
                start_ms,
                reduce: Reducer::new(h.heartbeat_s),
                minutes: Aggregator::new(MINUTE_S),
                hours: Aggregator::new(HOUR_S),
                states: HashMap::new(),
                seen_seq: plant.log().all().last().map(|e| e.seq),
                samples: Vec::new(),
                aggs: (Vec::new(), Vec::new()),
                changes: Vec::new(),
                events: Vec::new(),
            });
        }
        let Some(o) = &mut self.open else { return };
        let ts_ms = o.start_ms + (t_s * 1000.0) as i64;
        for s in &plant.project.sensors {
            let value = plant.readings().get(&s.id).copied().unwrap_or(f64::NAN);
            let quality = plant.diagnosis(&s.id).status.code();
            if o.reduce
                .keep(&s.tag, t_s, value, band_for(s, h.band_pct), quality)
            {
                o.samples.push(Sample {
                    tag: s.tag.clone(),
                    t_s,
                    ts_ms,
                    value,
                    quality,
                });
            }
            if let Some((tag, b)) = o.minutes.push(&s.tag, t_s, value) {
                o.aggs.0.push(aggregate(tag, b, o.start_ms));
            }
            if let Some((tag, b)) = o.hours.push(&s.tag, t_s, value) {
                o.aggs.1.push(aggregate(tag, b, o.start_ms));
            }
        }
        for e in &plant.project.equipment {
            let state = e.state.label();
            // Sin copiar el id en cada paso: solo al cambiar de estado.
            if o.states.get(&e.id) != Some(&state) {
                o.states.insert(e.id.clone(), state);
                o.changes.push(StateChange {
                    t_s,
                    ts_ms,
                    source: e.tag.clone(),
                    state: state.into(),
                });
            }
        }
        let seen = o.seen_seq;
        let all = plant.log().all();
        // En orden de `seq`: saltar lo visto sin recorrer toda la bitácora en cada paso.
        let start = all.partition_point(|e| seen.is_some_and(|s| e.seq <= s));
        for e in &all[start..] {
            o.events.push(RunEvent {
                seq: e.seq,
                t_s,
                ts_ms,
                source: e.source_id.0.clone(),
                severity: format!("{:?}", e.severity),
                message: e.message(),
                alarm: matches!(
                    e.kind,
                    EventKind::AlertRaised { .. }
                        | EventKind::AlertAcknowledged { .. }
                        | EventKind::AlertResolved { .. }
                        | EventKind::AlertReturned { .. }
                ),
            });
            o.seen_seq = Some(e.seq);
        }
    }

    /// Manda lo juntado al escritor (o a memoria).
    pub fn flush(&mut self) {
        let Some(o) = &mut self.open else { return };
        let (run_id, pid) = (o.id.clone(), self.project_id.clone());
        let mut out = Vec::new();
        if !o.samples.is_empty() {
            out.push(Batch::Samples {
                run_id: run_id.clone(),
                project_id: pid.clone(),
                rows: std::mem::take(&mut o.samples),
            });
        }
        for (hour, rows) in [
            (false, std::mem::take(&mut o.aggs.0)),
            (true, std::mem::take(&mut o.aggs.1)),
        ] {
            if !rows.is_empty() {
                out.push(Batch::Aggregates {
                    run_id: run_id.clone(),
                    project_id: pid.clone(),
                    hour,
                    rows,
                });
            }
        }
        if !o.changes.is_empty() {
            out.push(Batch::States {
                run_id: run_id.clone(),
                rows: std::mem::take(&mut o.changes),
            });
        }
        if !o.events.is_empty() {
            out.push(Batch::Events {
                run_id,
                rows: std::mem::take(&mut o.events),
            });
        }
        for b in out {
            self.send(b);
        }
    }

    /// Cierra la corrida con su reporte de estadísticas (reinicio, cambio de proyecto, salir).
    pub fn close(&mut self, plant: &Plant, t_s: f64) {
        if let Some(o) = &mut self.open {
            let rest: Vec<_> = o.minutes.flush();
            for (tag, b) in rest {
                o.aggs.0.push(aggregate(tag, b, o.start_ms));
            }
            for (tag, b) in o.hours.flush() {
                o.aggs.1.push(aggregate(tag, b, o.start_ms));
            }
        }
        self.flush();
        let Some(o) = self.open.take() else { return };
        self.send(Batch::Close {
            run_id: o.id,
            ended_ms: o.start_ms + (t_s * 1000.0) as i64,
            sim_s: t_s,
            report: Some(report_with_costs_json(
                &brew_core::stats::report(plant, None),
                &brew_core::cost::run_cost(plant),
            )),
        });
        if let Some(h) = &self.historian {
            h.flush();
        }
    }

    /// El proyecto pasó a la base: abre el escritor y le manda lo que esperaba en memoria.
    pub fn attach(&mut self, path: &std::path::Path, project_id: &str) -> Result<usize, String> {
        let h = Historian::spawn(path).map_err(|e| e.to_string())?;
        self.project_id = project_id.to_string();
        let pending = std::mem::take(&mut self.pending);
        let n = pending.len();
        for mut b in pending {
            match &mut b {
                Batch::Begin(i) => i.project_id = project_id.to_string(),
                Batch::Samples { project_id: p, .. } | Batch::Aggregates { project_id: p, .. } => {
                    *p = project_id.to_string()
                }
                _ => {}
            }
            h.send(b);
        }
        self.historian = Some(h);
        Ok(n)
    }

    /// Error de escritura pendiente de mostrar.
    pub fn take_error(&self) -> Option<String> {
        self.historian.as_ref().and_then(|h| h.take_error())
    }
}
