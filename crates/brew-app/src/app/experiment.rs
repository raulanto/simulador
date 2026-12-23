//! Pestaña «Experimentos» (ADR 0007): borrador del experimento elegido, guardar o quitar con
//! deshacer, y la corrida en marcha. Las réplicas corren en hilos aparte (`brew_io::experiment`);
//! el reloj de la ventana recoge lo que llega por el canal y, al terminar, la corrida se guarda en
//! el proyecto con `EditCommand::RecordExperimentRun`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};

use brew_core::experiment::{Experiment, ExperimentRun, problems};
use brew_core::{Command, EditCommand, ElementId};
use brew_io::experiment::{Update, run_experiment, workers};
use gpui::{App, Context};

use super::PlantWindow;
use super::store_form::{Sheet, number};

pub const EXP_NAME: &str = "exp-nombre";
pub const EXP_REPS: &str = "exp-replicas";
pub const EXP_SEED: &str = "exp-semilla";
pub const EXP_MIN: &str = "exp-duracion";
pub const EXP_WARM: &str = "exp-calentamiento";

pub fn experiment_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (EXP_NAME, "Escenario base"),
        (EXP_REPS, "10"),
        (EXP_SEED, "1"),
        (EXP_MIN, "60"),
        (EXP_WARM, "0"),
    ]
    .into_iter()
}

/// Una corrida en marcha: lo que ya llegó y cómo pararla.
pub struct Job {
    pub experiment: Experiment,
    /// Proyecto de donde salió: si se cambió de proyecto, la corrida no se guarda en otro.
    project: String,
    pub replicas: Vec<(u32, Vec<Option<f64>>)>,
    pub failed: Vec<(u32, String)>,
    pub workers: usize,
    /// Cuándo arrancó, para estimar lo que falta.
    pub started: std::time::Instant,
    cancel: Arc<AtomicBool>,
    rx: Receiver<Update>,
}

impl Job {
    pub fn done(&self) -> usize {
        self.replicas.len() + self.failed.len()
    }

    /// Segundos que faltan al ritmo de lo que ya terminó; `None` hasta la primera réplica.
    pub fn remaining_s(&self) -> Option<f64> {
        let done = self.done();
        let left = (self.experiment.replications as usize).saturating_sub(done);
        (done > 0).then(|| self.started.elapsed().as_secs_f64() / done as f64 * left as f64)
    }
}

#[derive(Default)]
pub struct ExperimentUi {
    pub draft: Option<Experiment>,
    pub job: Option<Job>,
    /// Corrida que se muestra; `None`: la última.
    pub shown: Option<ElementId>,
    /// Corrida contra la que se compara la que se muestra.
    pub compare: Option<ElementId>,
    /// Variable de la gráfica de resultados.
    pub chart_var: usize,
    /// Gráfica por réplica (`false`) o histograma.
    pub histogram: bool,
    /// Orden de la tabla por réplica: `None` por réplica, `Some(i)` por la variable i.
    pub sort: Option<usize>,
}

impl PlantWindow {
    pub fn open_experiments(&mut self, cx: &mut Context<Self>) {
        if self.experiments.draft.is_none() {
            let first = self
                .plant
                .as_ref()
                .ok()
                .and_then(|p| p.project.experiments.list.first().map(|e| e.id.clone()));
            self.pick_experiment(first, cx);
        }
        self.open_sheet(Sheet::Experiments);
    }

    /// `None`: uno nuevo con lo mínimo para correr.
    pub fn pick_experiment(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let Ok(plant) = self.plant.as_ref() else {
            return;
        };
        let ex = &plant.project.experiments;
        let draft = match id.as_ref().and_then(|id| ex.get(id)) {
            Some(e) => e.clone(),
            None => {
                let n = ex.list.len() + 1;
                let mut e = Experiment::new(ex.next_id("exp"), format!("Experimento {n}"));
                e.start_sequence = plant.project.sequences.first().map(|s| s.id.clone());
                e
            }
        };
        let texts = [
            (EXP_NAME, draft.name.clone()),
            (EXP_REPS, draft.replications.to_string()),
            (EXP_SEED, draft.base_seed.to_string()),
            (EXP_MIN, format!("{}", draft.duration_s / 60.0)),
            (EXP_WARM, format!("{}", draft.warmup_s / 60.0)),
        ];
        for (key, value) in texts {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
        self.experiments.draft = Some(draft);
        self.experiments.shown = None;
        self.experiments.compare = None;
        self.experiments.chart_var = 0;
        self.experiments.sort = None;
    }

    /// El borrador con lo escrito en los campos (para validar en línea y para guardar).
    pub fn typed_experiment(&self, cx: &App) -> Option<Experiment> {
        let f = &self.form;
        let mut d = self.experiments.draft.clone()?;
        d.name = f.text(EXP_NAME, cx);
        d.replications = f.text(EXP_REPS, cx).parse().unwrap_or(0);
        d.base_seed = f.text(EXP_SEED, cx).parse().unwrap_or(d.base_seed);
        d.duration_s = number(&f.text(EXP_MIN, cx)) * 60.0;
        d.warmup_s = number(&f.text(EXP_WARM, cx)) * 60.0;
        Some(d)
    }

    /// Lo escrito en los campos pasa al borrador.
    fn commit_experiment(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = self.typed_experiment(cx) {
            self.experiments.draft = Some(d);
        }
    }

    /// Una copia del elegido, sin guardar, para probar otro escenario con las mismas semillas.
    pub fn duplicate_experiment(&mut self, cx: &mut Context<Self>) {
        let Some(mut d) = self.typed_experiment(cx) else {
            return;
        };
        let Ok(plant) = self.plant.as_ref() else {
            return;
        };
        d.id = plant.project.experiments.next_id("exp");
        d.name = format!("{} (copia)", d.name);
        self.pick_experiment(None, cx);
        let texts = [(EXP_NAME, d.name.clone())];
        for (key, value) in texts {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
        self.experiments.draft = Some(d);
    }

    pub fn change_experiment(&mut self, f: impl FnOnce(&mut Experiment)) {
        if let Some(d) = self.experiments.draft.as_mut() {
            f(d);
        }
    }

    /// Guarda el borrador; devuelve si quedó guardado.
    pub fn save_experiment(&mut self, cx: &mut Context<Self>) -> bool {
        self.commit_experiment(cx);
        let Some(d) = self.experiments.draft.clone() else {
            return false;
        };
        self.run(Command::Edit(EditCommand::SetExperiment {
            experiment: Box::new(d),
        }));
        self.status.is_none()
    }

    pub fn remove_experiment(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.experiments.draft.as_ref().map(|d| d.id.clone()) else {
            return;
        };
        self.run(Command::Edit(EditCommand::RemoveExperiment {
            experiment_id: id,
        }));
        if self.status.is_none() {
            self.experiments.draft = None;
            self.pick_experiment(None, cx);
        }
    }

    /// Guarda el borrador y lo corre.
    pub fn run_draft(&mut self, cx: &mut Context<Self>) {
        if !self.save_experiment(cx) {
            return;
        }
        if let Some(id) = self.experiments.draft.as_ref().map(|d| d.id.clone()) {
            self.status = self.start_experiment(&id).err();
        }
    }

    /// Arranca las réplicas de un experimento guardado en hilos aparte.
    pub fn start_experiment(&mut self, id: &ElementId) -> Result<String, String> {
        if self.experiments.job.is_some() {
            return Err("Ya corre un experimento: espera o cancélalo.".into());
        }
        let Ok(plant) = &self.plant else {
            return Err("No hay proyecto abierto.".into());
        };
        let project = plant.project.clone();
        let exp = project
            .experiments
            .get(id)
            .cloned()
            .ok_or_else(|| format!("No hay experimento {id}."))?;
        let why = problems(&project, &exp);
        if !why.is_empty() {
            return Err(why.join("; "));
        }
        // El ajuste de la app pone un tope; nunca más que núcleos ni réplicas.
        let n = match self.prefs.thread_limit() {
            Some(t) => t
                .min(exp.replications.max(1) as usize)
                .min(std::thread::available_parallelism().map_or(2, |n| n.get())),
            None => workers(exp.replications),
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let (stop, job_exp) = (cancel.clone(), exp.clone());
        std::thread::spawn(move || run_experiment(&project, &job_exp, n, &stop, &tx));
        let text = format!(
            "Corriendo «{}»: {} réplicas en {n} hilos.",
            exp.name, exp.replications
        );
        self.experiments.job = Some(Job {
            project: plant.project.name.clone(),
            experiment: exp,
            replicas: Vec::new(),
            failed: Vec::new(),
            workers: n,
            started: std::time::Instant::now(),
            cancel,
            rx,
        });
        Ok(text)
    }

    pub fn cancel_experiment(&mut self) {
        if let Some(job) = &self.experiments.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Lo llama el reloj de la ventana: recoge réplicas y, al terminar, guarda la corrida.
    /// Devuelve si llegó algo (para repintar).
    pub fn poll_experiment(&mut self) -> bool {
        let Some(job) = self.experiments.job.as_mut() else {
            return false;
        };
        let mut changed = false;
        let mut finished = None;
        while let Ok(u) = job.rx.try_recv() {
            changed = true;
            match u {
                Update::Replica { k, values } => job.replicas.push((k, values)),
                Update::Failed { k, reason } => job.failed.push((k, reason)),
                Update::Finished { cancelled } => finished = Some(cancelled),
            }
        }
        let Some(cancelled) = finished else {
            return changed;
        };
        let Some(job) = self.experiments.job.take() else {
            return true;
        };
        let Ok(plant) = &self.plant else { return true };
        // shortcut: se reconoce el proyecto por nombre; con un id de proyecto sería exacto.
        if plant.project.name != job.project
            || plant.project.experiments.get(&job.experiment.id).is_none()
        {
            self.status = Some(format!(
                "La corrida de «{}» terminó en otro proyecto y no se guardó.",
                job.experiment.name
            ));
            return true;
        }
        let id = plant.project.experiments.next_id("cor");
        let failed = job
            .failed
            .first()
            .map(|(k, why)| format!("réplica {}: {why}", k + 1));
        let run = ExperimentRun::new(
            id,
            job.experiment,
            jiff::Timestamp::now(),
            env!("CARGO_PKG_VERSION"),
            job.replicas,
            cancelled,
        );
        // Al historial de la base de una vez (ADR 0009); el documento guarda las últimas 20.
        if let (Some(db), Ok(plant)) = (&self.db, &self.plant)
            && let Err(e) =
                db.ws
                    .borrow_mut()
                    .record_experiment_run(&db.project_id, &plant.project, &run)
        {
            self.status = Some(format!("La corrida no pasó al historial: {e}"));
        }
        self.run(Command::Edit(EditCommand::RecordExperimentRun {
            run: Box::new(run),
        }));
        self.experiments.shown = None;
        if self.status.is_none() {
            self.status = failed.map(|f| format!("Una réplica no corrió: {f}"));
        }
        true
    }
}
