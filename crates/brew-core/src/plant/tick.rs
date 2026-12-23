//! Un paso de simulación: lecturas nuevas, alertas, disparos de interbloqueo, secuencia y etapa.

use jiff::Timestamp;

use super::Plant;
use crate::readings::Readings;

impl Plant {
    /// Avanza `dt_s` segundos con las lecturas que dio la fuente de señales.
    pub fn tick(&mut self, dt_s: f64, readings: Readings, wall_time: Timestamp) {
        self.actor = None;
        self.wall_time = wall_time;
        self.sim_time_s += dt_s;
        self.readings = readings;
        self.unreliable.clear();
        self.diagnose_readings();
        self.evaluate_alerts();
        self.trip_interlocks();
        self.trip_overloads();
        self.advance_manufacturing(dt_s);
        self.advance_packaging(dt_s);
        self.advance_supply(dt_s);
        self.advance_transport(dt_s);
        self.advance_sequence(dt_s);
        self.advance_stage();
        self.stats.observe(&self.project, dt_s);
        self.stats.observe_readings(&self.readings, dt_s);
    }
}
