//! Lo que sale de los experimentos: el estado para la consola y la corrida en CSV.

use super::PlantWindow;

impl PlantWindow {
    /// Para la consola: la corrida en marcha y la última de cada experimento.
    pub fn experiment_status(&self) -> Vec<String> {
        let Ok(plant) = &self.plant else {
            return vec![];
        };
        let ex = &plant.project.experiments;
        let mut out: Vec<String> = self
            .experiments
            .job
            .iter()
            .map(|j| {
                format!(
                    "En marcha «{}»: {} de {} réplicas en {} hilos.",
                    j.experiment.name,
                    j.done(),
                    j.experiment.replications,
                    j.workers
                )
            })
            .collect();
        for e in &ex.list {
            out.push(match ex.runs_of(&e.id).next() {
                None => format!("{}: sin corridas.", e.name),
                Some(r) => {
                    let first = e.responses.first().zip(r.summary.first());
                    format!(
                        "{}: {} réplicas{} · {}",
                        e.name,
                        r.values.len(),
                        if r.cancelled { " (cancelada)" } else { "" },
                        first.map_or("—".into(), |(k, s)| format!(
                            "{} = {:.3} ± {:.3}",
                            k.label(&plant.project),
                            s.mean,
                            s.half_width
                        ))
                    )
                }
            });
        }
        if out.is_empty() {
            out.push("No hay experimentos en este proyecto.".into());
        }
        out
    }

    /// Guarda la última corrida del experimento elegido en CSV junto al proyecto.
    pub fn export_experiment_csv(&mut self) {
        let Ok(plant) = &self.plant else { return };
        let Some(id) = self.experiments.draft.as_ref().map(|d| d.id.clone()) else {
            return;
        };
        let shown = self.experiments.shown.clone();
        let runs: Vec<_> = plant.project.experiments.runs_of(&id).collect();
        let picked = runs.iter().find(|r| Some(&r.id) == shown.as_ref());
        let Some(run) = picked.or(runs.first()).copied() else {
            self.status = Some("Ese experimento aún no tiene corridas.".into());
            return;
        };
        let csv = run.csv(&plant.project);
        let name: String = run
            .experiment
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let file = format!("{name}-{}.csv", run.id);
        let path = if self.db.is_some() {
            std::env::current_dir().unwrap_or_default().join(file)
        } else {
            std::path::Path::new(&self.path).with_file_name(file)
        };
        self.status = Some(match std::fs::write(&path, csv) {
            Ok(()) => format!("Corrida exportada a {}", path.display()),
            Err(e) => format!("No se pudo exportar la corrida: {e}"),
        });
    }
}
