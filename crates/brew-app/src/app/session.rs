//! Sesión de simulación de la ventana: el driver, la velocidad y las tendencias de los sensores.

use std::collections::{BTreeMap, VecDeque};

use brew_core::{ElementId, Mode, Plant, Project};
use brew_io::SimDriver;
use brew_sim::{DEFAULT_DT_S, Speed};
use jiff::Timestamp;

/// Semilla de la sesión; la misma semilla repite la misma corrida.
pub const SEED: u64 = 42;
/// Puntos que guarda cada tendencia.
const TREND_LEN: usize = 240;

pub struct SimSession {
    pub driver: SimDriver,
    pub running: bool,
    pub speed: Speed,
    /// Pasos de simulación pendientes de correr, con fracción.
    credit: f64,
    pub trends: BTreeMap<ElementId, VecDeque<f64>>,
    /// Pasos corridos desde el último reinicio; la gráfica lo usa para deslizarse.
    pub pushed: u64,
}

impl SimSession {
    pub fn new(project: &Project) -> Self {
        Self {
            driver: SimDriver::new(project, SEED, DEFAULT_DT_S),
            running: false,
            speed: Speed::default(),
            credit: 0.0,
            trends: BTreeMap::new(),
            pushed: 0,
        }
    }

    pub fn time_s(&self) -> f64 {
        self.driver.simulation().time_s()
    }

    /// Corre los pasos que tocan en `real_s` segundos de reloj. Devuelve si corrió alguno.
    pub fn advance(&mut self, plant: &mut Plant, real_s: f64) -> bool {
        if !self.running || plant.project.mode == Mode::Real {
            return false;
        }
        self.credit += real_s * f64::from(self.speed.factor()) / DEFAULT_DT_S;
        let steps = self.credit.floor();
        self.credit -= steps;
        for _ in 0..steps as u32 {
            self.step(plant);
        }
        steps > 0.0
    }

    /// Un paso de simulación, aunque esté detenida (botón «Un paso»).
    pub fn step(&mut self, plant: &mut Plant) {
        self.driver.mirror(&plant.project);
        self.driver.absorb(plant.log().all());
        let readings = self.driver.step();
        for (id, v) in &readings {
            let trend = self.trends.entry(id.clone()).or_default();
            if trend.len() == TREND_LEN {
                trend.pop_front();
            }
            trend.push_back(*v);
        }
        self.pushed += 1;
        plant.tick(DEFAULT_DT_S, readings, Timestamp::now());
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
