//! Motor de simulación determinista: paso fijo y semilla explícita. Esqueleto; el modelo físico llega en la fase 1c.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

/// Paso por defecto, en s.
pub const DEFAULT_DT_S: f64 = 1.0;

#[derive(Debug, Clone)]
pub struct Simulation {
    pub dt_s: f64,
    pub seed: u64,
    time_s: f64,
    steps: u64,
    // Reservado para el ruido de los sensores (fase 1c).
    _rng: ChaCha8Rng,
}

impl Simulation {
    pub fn new(seed: u64, dt_s: f64) -> Self {
        Self {
            dt_s,
            seed,
            time_s: 0.0,
            steps: 0,
            _rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// Tiempo de simulación en s. Se calcula por pasos para no acumular error de redondeo.
    pub fn time_s(&self) -> f64 {
        self.time_s
    }

    pub fn step(&mut self) {
        self.steps += 1;
        self.time_s = self.steps as f64 * self.dt_s;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_advances_by_fixed_step() {
        let mut sim = Simulation::new(42, 0.1);
        for _ in 0..10 {
            sim.step();
        }
        assert!((sim.time_s() - 1.0).abs() < 1e-12);
    }
}
