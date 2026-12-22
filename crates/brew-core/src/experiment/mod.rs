//! Experimentos (ADR 0007): correr el proyecto muchas veces sin la ventana, cada réplica con
//! su semilla, medir variables de respuesta después de un calentamiento y resumirlas con su
//! intervalo de confianza. Aquí van la definición, la validación, las semillas, las medidas y
//! el resumen; el ejecutor está en `brew-io` (necesita el motor).

mod check;
mod measure;
mod response;
mod seed;
mod stats;

pub use measure::Collector;
pub use response::ResponseKind;
pub use seed::replica_seed;
pub use stats::{Summary, t_975};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::id::ElementId;

/// Cómo se deriva la semilla de cada réplica.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeedMode {
    /// La réplica k usa la misma semilla en todos los experimentos con la misma semilla base:
    /// números aleatorios comunes, para comparar escenarios con menos ruido.
    #[default]
    Common,
    /// Cada experimento tiene sus propias semillas (se mezcla su id).
    Independent,
}

impl SeedMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "Números comunes (comparar escenarios)",
            Self::Independent => "Independientes por experimento",
        }
    }
}

/// Un cambio del escenario sobre el proyecto, solo para las réplicas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Override {
    /// Potencia de un equipo, W.
    Power { equipment_id: ElementId, watts: f64 },
    /// Temperatura ambiente, °C.
    Ambient { celsius: f64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Experiment {
    pub id: ElementId,
    pub name: String,
    pub replications: u32,
    pub base_seed: u64,
    #[serde(default)]
    pub seeds: SeedMode,
    /// Tiempo simulado de cada réplica, s.
    pub duration_s: f64,
    /// Lo que se descarta al inicio, s.
    #[serde(default)]
    pub warmup_s: f64,
    /// Secuencia que arranca al inicio de cada réplica.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_sequence: Option<ElementId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overrides: Vec<Override>,
    pub responses: Vec<ResponseKind>,
}

impl Experiment {
    /// Uno nuevo con lo mínimo para correr: 10 réplicas de una hora, energía y etapa.
    pub fn new(id: ElementId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            replications: 10,
            base_seed: 1,
            seeds: SeedMode::Common,
            duration_s: 3600.0,
            warmup_s: 0.0,
            start_sequence: None,
            overrides: Vec::new(),
            responses: vec![ResponseKind::EnergyKwh, ResponseKind::StageReached],
        }
    }

    pub fn seed(&self, k: u32) -> u64 {
        replica_seed(self.seeds, self.base_seed, &self.id, k)
    }
}

/// Una corrida guardada: definición, semillas, valores por réplica y resumen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperimentRun {
    pub id: ElementId,
    pub experiment: Experiment,
    pub at: Timestamp,
    /// Versión del programa que la corrió.
    pub engine: String,
    pub seeds: Vec<u64>,
    /// Por réplica, un valor por variable (`None`: no se pudo medir, p. ej. sin lecturas).
    pub values: Vec<Vec<Option<f64>>>,
    pub summary: Vec<Summary>,
    /// Si se canceló antes de terminar todas las réplicas.
    #[serde(default)]
    pub cancelled: bool,
}

impl ExperimentRun {
    /// Arma la corrida y su resumen con las réplicas en el orden de su número.
    pub fn new(
        id: ElementId,
        experiment: Experiment,
        at: Timestamp,
        engine: impl Into<String>,
        mut replicas: Vec<(u32, Vec<Option<f64>>)>,
        cancelled: bool,
    ) -> Self {
        replicas.sort_by_key(|(k, _)| *k);
        let seeds = replicas.iter().map(|(k, _)| experiment.seed(*k)).collect();
        let values: Vec<Vec<Option<f64>>> = replicas.into_iter().map(|(_, v)| v).collect();
        let summary = (0..experiment.responses.len())
            .map(|j| {
                let col: Vec<f64> = values
                    .iter()
                    .filter_map(|r| r.get(j).copied().flatten())
                    .collect();
                Summary::of(&col)
            })
            .collect();
        Self {
            id,
            experiment,
            at,
            engine: engine.into(),
            seeds,
            values,
            summary,
            cancelled,
        }
    }

    /// Tabla en CSV: una fila por réplica y, al final, el resumen.
    pub fn csv(&self, project: &crate::project::Project) -> String {
        let names: Vec<String> = self
            .experiment
            .responses
            .iter()
            .map(|r| r.label(project).replace(';', ","))
            .collect();
        let mut out = format!("réplica;semilla;{}\n", names.join(";"));
        for (k, row) in self.values.iter().enumerate() {
            let cells: Vec<String> = row
                .iter()
                .map(|v| v.map_or(String::new(), |v| format!("{v}")))
                .collect();
            let seed = self.seeds.get(k).copied().unwrap_or_default();
            out += &format!("{};{seed};{}\n", k + 1, cells.join(";"));
        }
        type Stat = fn(&Summary) -> f64;
        let rows: [(&str, Stat); 5] = [
            ("media", |s| s.mean),
            ("desviación", |s| s.sd),
            ("semiancho IC 95 %", |s| s.half_width),
            ("mínimo", |s| s.min),
            ("máximo", |s| s.max),
        ];
        for (name, pick) in rows {
            let cells: Vec<String> = self
                .summary
                .iter()
                .map(|s| format!("{}", pick(s)))
                .collect();
            out += &format!("{name};;{}\n", cells.join(";"));
        }
        out
    }
}

/// Lo de un proyecto: definiciones y corridas guardadas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Experiments {
    #[serde(default)]
    pub list: Vec<Experiment>,
    #[serde(default)]
    pub runs: Vec<ExperimentRun>,
}

/// Corridas que se guardan por experimento en el documento del proyecto.
// shortcut: un tope fijo en el documento; la fase C las pasa a la base con retención.
pub const RUNS_KEPT: usize = 20;

impl Experiments {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty() && self.runs.is_empty()
    }

    pub fn get(&self, id: &ElementId) -> Option<&Experiment> {
        self.list.iter().find(|e| &e.id == id)
    }

    pub fn by_name(&self, name: &str) -> Option<&Experiment> {
        self.list
            .iter()
            .find(|e| e.name.to_lowercase() == name.to_lowercase() || e.id.0 == name)
    }

    /// Corridas de un experimento, la más nueva primero.
    pub fn runs_of<'a>(&'a self, id: &'a ElementId) -> impl Iterator<Item = &'a ExperimentRun> {
        self.runs
            .iter()
            .rev()
            .filter(move |r| &r.experiment.id == id)
    }

    /// Un id `exp-NNN` libre.
    pub fn next_id(&self, prefix: &str) -> ElementId {
        (1..)
            .map(|n| ElementId::new(format!("{prefix}-{n:03}")))
            .find(|id| {
                self.list.iter().all(|e| &e.id != id) && self.runs.iter().all(|r| &r.id != id)
            })
            .unwrap_or_else(|| ElementId::new(prefix))
    }

    /// Agrega una corrida y deja solo las últimas `RUNS_KEPT` de su experimento.
    pub fn record(&mut self, run: ExperimentRun) {
        let id = run.experiment.id.clone();
        self.runs.push(run);
        let mine = self.runs.iter().filter(|r| r.experiment.id == id).count();
        let mut drop = mine.saturating_sub(RUNS_KEPT);
        self.runs.retain(|r| {
            if drop > 0 && r.experiment.id == id {
                drop -= 1;
                return false;
            }
            true
        });
    }
}

pub use check::{field_problems, problems};
