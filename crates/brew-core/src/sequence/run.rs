use std::collections::BTreeMap;

use super::Rng;
use crate::id::ElementId;
use crate::stats::{EntityStats, Tally, TimeStat};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Running,
    Paused,
    WaitingOperator,
    /// Un nodo de autorización espera a un supervisor.
    WaitingAuthorization,
    Finished,
    Aborted,
    Failed,
}

impl RunStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "En marcha",
            Self::Paused => "En pausa",
            Self::WaitingOperator => "Espera al operador",
            Self::WaitingAuthorization => "Espera autorización",
            Self::Finished => "Terminada",
            Self::Aborted => "Abortada",
            Self::Failed => "Falló",
        }
    }

    /// Ya no avanza: se puede iniciar otra.
    pub fn is_over(self) -> bool {
        matches!(self, Self::Finished | Self::Aborted | Self::Failed)
    }
}

/// Estado de un paso según el historial de la ejecución; el número son las visitas ya hechas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepMark {
    Pending,
    Done(u32),
    /// En curso; el número son las vueltas anteriores (saltos o «Ir a»).
    Now(u32),
    Failed,
}

/// Una ejecución de secuencia. El reloj del paso solo corre en marcha.
#[derive(Debug, Clone, PartialEq)]
pub struct SequenceRun {
    pub sequence_id: ElementId,
    pub step: usize,
    pub step_elapsed_s: f64,
    pub status: RunStatus,
    /// Intentos repetidos del paso actual (`OnFail::Retry`).
    pub attempts: u32,
    /// Pasos ya completados, en orden; el diagrama los marca.
    pub done: Vec<usize>,
    /// Paso donde falló, si falló.
    pub failed: Option<usize>,
    /// Si ya se aplicaron las acciones del paso actual.
    pub(crate) entered: bool,
    /// Lo que encendió la secuencia, para apagarlo si se detiene o se aborta.
    pub(crate) turned_on: Vec<ElementId>,
    /// La entidad que lleva el paso de arriba (la de referencia).
    pub entity: Entity,
    /// Las demás entidades en el diagrama (módulos estilo Arena).
    pub others: Vec<Token>,
    /// Contadores por nodo, por índice de paso.
    pub stats: Vec<NodeStats>,
    /// s en marcha, para la utilización.
    pub time_s: f64,
    pub(crate) rng: Rng,
    pub(crate) arrivals: Vec<Arrival>,
    /// Llamadas a procesos predefinidos: secuencia, nodo que llamó, a dónde volver y sus pasos hechos.
    pub(crate) stack: Vec<(ElementId, usize, Option<usize>, Vec<usize>)>,
    pub(crate) next_entity: u32,
    /// Entidades que salieron, por tipo (el nombre del Create; «Entidad» sin Create).
    pub entity_stats: BTreeMap<String, EntityStats>,
    /// Entidades en el sistema (trabajo en proceso) en el tiempo.
    pub wip: TimeStat,
    /// Desde cuándo se mide (`time_s` al terminar el calentamiento).
    pub since_s: f64,
}

/// Lo que lleva una entidad: su lote, sus atributos y cómo va en el nodo actual.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entity {
    pub id: u32,
    pub lot: Option<ElementId>,
    pub attrs: Vec<(String, String)>,
    pub quantity: f64,
    /// De qué nodo viene (para dibujarla recorriendo la flecha).
    pub from: Option<usize>,
    /// Tiempo que debe pasar en el nodo, ya muestreado.
    pub(crate) delay_s: f64,
    /// Está usando el recurso del nodo (no en su cola).
    pub seized: bool,
    /// Agrupa a otras (Batch): cuántas lleva.
    pub grouped: u32,
    /// Tipo de entidad: el nombre del Create que la creó.
    pub kind: String,
    /// `time_s` de la corrida cuando nació.
    pub born_s: f64,
    /// Espera en la cola del nodo actual y en todas.
    pub(crate) queue_here_s: f64,
    pub(crate) queue_s: f64,
    /// Tiempo por clase (`ValueClass::ALL`).
    pub(crate) by_class: [f64; 5],
    /// Paciencia en la fila de un Process, ya sorteada; 0 = espera lo que sea.
    pub(crate) patience_s: f64,
    /// Viajes que pidió en un Transport y espera.
    pub(crate) trip: Vec<u64>,
}

/// Una entidad más y dónde va.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub step: usize,
    pub step_elapsed_s: f64,
    pub(crate) attempts: u32,
    pub(crate) entered: bool,
    pub entity: Entity,
}

/// Lo que cuenta cada nodo, como los contadores de Arena.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NodeStats {
    pub entered: u32,
    /// s·recurso ocupados.
    pub busy_s: f64,
    /// Suma de Record.
    pub record: f64,
    /// Entidades esperando el recurso en el tiempo.
    pub queue: TimeStat,
    /// Espera en la cola por entidad.
    pub wait: Tally,
    /// Tiempo en el paso (sin la cola) por entidad.
    pub process: Tally,
    /// Recurso en uso en el tiempo (cuántas a la vez).
    pub busy: TimeStat,
    /// Entidades que no se formaron (fila llena) y que renunciaron en la fila.
    pub balked: u32,
    pub reneged: u32,
}

/// Llegadas pendientes de un Create.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Arrival {
    pub step: usize,
    pub left: u32,
    pub every_s: f64,
    pub wait_s: f64,
    /// Tiempo entre llegadas sorteado (`StepParams::interarrival`).
    pub every: Option<super::Distribution>,
    /// Tipo de las entidades que llegan.
    pub kind: String,
}

impl SequenceRun {
    pub(crate) fn new(sequence_id: ElementId, start: usize, seed: u64) -> Self {
        Self {
            sequence_id: sequence_id.clone(),
            step: start,
            step_elapsed_s: 0.0,
            status: RunStatus::Running,
            attempts: 0,
            done: Vec::new(),
            failed: None,
            entered: false,
            turned_on: Vec::new(),
            entity: Entity {
                id: 1,
                ..Entity::default()
            },
            others: Vec::new(),
            stats: Vec::new(),
            time_s: 0.0,
            // Una fuente por secuencia y semilla: réplicas distintas, misma réplica igual.
            rng: Rng::seeded(&format!("{seed}:{}", sequence_id.0)),
            arrivals: Vec::new(),
            stack: Vec::new(),
            next_entity: 2,
            entity_stats: BTreeMap::new(),
            wip: TimeStat::default(),
            since_s: 0.0,
        }
    }

    /// Sale de la fila sin ser atendida (abandono o renuncia): no cuenta en la espera ni en el
    /// tiempo del paso, que son de las atendidas.
    pub(crate) fn drop_out(&mut self, to: Option<usize>, reneged: bool) {
        let i = self.step;
        let kept = *self.stat(i);
        self.jump(to);
        let s = self.stat(i);
        (s.process, s.wait) = (kept.process, kept.wait);
        if reneged {
            s.reneged += 1;
        } else {
            s.balked += 1;
        }
    }

    /// Pasa al paso `to`; `None` (fin) deja el índice fuera de la lista.
    pub(crate) fn jump(&mut self, to: Option<usize>) {
        let (process, wait) = (self.step_elapsed_s, self.entity.queue_here_s);
        if self.step != usize::MAX {
            let s = self.stat(self.step);
            s.process.add(process);
            s.wait.add(wait);
        }
        self.entity.queue_here_s = 0.0;
        if to.is_none() {
            self.exit();
        }
        self.done.push(self.step);
        self.entity.from = Some(self.step);
        self.entity.seized = false;
        self.entity.delay_s = 0.0;
        self.step = to.unwrap_or(usize::MAX);
        self.attempts = 0;
        self.restart();
    }

    /// Estado del paso `i`: por visitas en `done`, no por su lugar en el grafo.
    pub fn mark(&self, i: usize) -> StepMark {
        let visits = self.done.iter().filter(|&&d| d == i).count() as u32;
        if self.failed == Some(i) {
            StepMark::Failed
        } else if !self.status.is_over() && self.step == i {
            StepMark::Now(visits)
        } else if visits > 0 {
            StepMark::Done(visits)
        } else {
            StepMark::Pending
        }
    }

    /// Vuelve a entrar al paso actual.
    pub(crate) fn restart(&mut self) {
        self.step_elapsed_s = 0.0;
        self.entered = false;
    }
}

impl SequenceRun {
    /// Cambia la entidad de referencia por la `k` de `others`.
    pub(crate) fn swap(&mut self, k: usize) {
        let Some(t) = self.others.get_mut(k) else {
            return;
        };
        std::mem::swap(&mut self.step, &mut t.step);
        std::mem::swap(&mut self.step_elapsed_s, &mut t.step_elapsed_s);
        std::mem::swap(&mut self.attempts, &mut t.attempts);
        std::mem::swap(&mut self.entered, &mut t.entered);
        std::mem::swap(&mut self.entity, &mut t.entity);
    }

    pub(crate) fn stat(&mut self, i: usize) -> &mut NodeStats {
        if self.stats.len() <= i {
            self.stats.resize(i + 1, NodeStats::default());
        }
        &mut self.stats[i]
    }

    /// Una entidad nueva en el paso `step`, sin entrar todavía.
    pub(crate) fn spawn(&mut self, step: usize, entity: Entity) {
        let id = self.next_entity;
        self.next_entity += 1;
        self.others.push(Token {
            step,
            step_elapsed_s: 0.0,
            attempts: 0,
            entered: false,
            entity: Entity {
                id,
                born_s: self.time_s,
                ..entity
            },
        });
    }

    /// Entidades ya adentro del paso `i` (sin las que llegaron y aún no entran).
    pub(crate) fn inside(&self, i: usize) -> u32 {
        let lead = u32::from(self.step == i && self.entered);
        lead + self
            .others
            .iter()
            .filter(|t| t.step == i && t.entered)
            .count() as u32
    }

    /// Entidades en el paso `i`: (usando el recurso, en cola).
    pub fn at(&self, i: usize) -> (u32, u32) {
        let lead = (self.step == i).then_some(self.entity.seized);
        let all = self
            .others
            .iter()
            .filter(|t| t.step == i)
            .map(|t| t.entity.seized)
            .chain(lead);
        all.fold(
            (0, 0),
            |(s, q), seized| if seized { (s + 1, q) } else { (s, q + 1) },
        )
    }

    /// Todas las entidades vivas con su paso, la de referencia primero.
    pub fn entities(&self) -> impl Iterator<Item = (usize, &Entity)> {
        std::iter::once((self.step, &self.entity))
            .chain(self.others.iter().map(|t| (t.step, &t.entity)))
            .filter(|(s, _)| *s != usize::MAX)
    }
}

impl SequenceRun {
    /// Nodo de `seq` que espera a un proceso predefinido en marcha, si `seq` llamó a otra.
    pub fn calling(&self, seq: &ElementId) -> Option<usize> {
        self.stack
            .iter()
            .find(|(s, ..)| s == seq)
            .map(|(_, i, ..)| *i)
    }
}
