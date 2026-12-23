//! Sesión de simulación de la ventana: el driver, la velocidad y las tendencias de los sensores.

use std::collections::{BTreeMap, VecDeque};

use brew_core::{ElementId, Mode, Plant, Project};
use brew_io::SimDriver;
use brew_sim::Speed;
use jiff::Timestamp;

/// Puntos que guarda cada tendencia.
const TREND_LEN: usize = 240;

pub struct SimSession {
    pub driver: SimDriver,
    pub running: bool,
    pub speed: Speed,
    /// Semilla y paso de la configuración del proyecto; la misma semilla repite la misma corrida.
    pub seed: u64,
    pub dt_s: f64,
    /// Pasos de simulación pendientes de correr, con fracción.
    credit: f64,
    pub trends: BTreeMap<ElementId, VecDeque<f64>>,
    /// Pasos corridos desde el último reinicio; la gráfica lo usa para deslizarse.
    pub pushed: u64,
    /// Entidades en el sistema y en cola por paso, para la pestaña Estadísticas.
    pub flow: VecDeque<(f64, f64)>,
    /// Inicio de la sesión en ms UTC: las marcas del historial parten de aquí.
    pub start_ms: i64,
}

impl SimSession {
    pub fn new(project: &Project) -> Self {
        let sim = &project.settings.simulation;
        let speed = Speed::ALL.into_iter().find(|s| s.factor() == sim.speed);
        let mut driver = SimDriver::new(project, sim.seed, sim.dt_s);
        // Las marcas de las muestras parten de la hora UTC en que se abre la simulación.
        let now = jiff::Timestamp::now();
        driver.set_epoch(now);
        Self {
            driver,
            running: false,
            speed: speed.unwrap_or_default(),
            seed: sim.seed,
            dt_s: sim.dt_s,
            credit: 0.0,
            trends: BTreeMap::new(),
            pushed: 0,
            flow: VecDeque::new(),
            start_ms: now.as_millisecond(),
        }
    }

    pub fn time_s(&self) -> f64 {
        self.driver.simulation().time_s()
    }

    /// Corre los pasos que tocan en `real_s` segundos de reloj. Devuelve si corrió alguno.
    pub fn advance(
        &mut self,
        plant: &mut Plant,
        real_s: f64,
        history: &mut super::history::Recorder,
    ) -> bool {
        if !self.running || plant.project.mode == Mode::Real {
            return false;
        }
        self.credit += real_s * f64::from(self.speed.factor()) / self.dt_s;
        let steps = self.credit.floor();
        self.credit -= steps;
        for _ in 0..steps as u32 {
            self.step(plant, history);
        }
        if steps > 0.0 {
            history.flush();
        }
        steps > 0.0
    }

    /// Un paso de simulación, aunque esté detenida (botón «Un paso»).
    pub fn step(&mut self, plant: &mut Plant, history: &mut super::history::Recorder) {
        self.driver.mirror(&plant.project);
        self.driver.absorb(plant.log().all());
        let readings = self.driver.step();
        for (id, v) in &readings {
            if !self.trends.contains_key(id) {
                self.trends.insert(id.clone(), VecDeque::new());
            }
            let Some(trend) = self.trends.get_mut(id) else {
                continue;
            };
            if trend.len() == TREND_LEN {
                trend.pop_front();
            }
            trend.push_back(*v);
        }
        self.pushed += 1;
        plant.tick(self.dt_s, readings, Timestamp::now());
        plant.observe_piping(self.driver.simulation().observations());
        history.observe(plant, self.time_s(), self.seed, self.start_ms);
        if let Some(r) = plant.run() {
            let queued: u32 = (0..r.stats.len()).map(|i| r.at(i).1).sum();
            if self.flow.len() == TREND_LEN {
                self.flow.pop_front();
            }
            self.flow
                .push_back((r.entities().count() as f64, f64::from(queued)));
        }
    }
}

/// «01:02:03» a partir de segundos.
pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn clock_formats_hours_minutes_seconds() {
        assert_eq!(clock(3723.4), "01:02:03");
    }
}
