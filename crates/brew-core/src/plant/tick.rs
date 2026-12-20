//! Un paso de simulación: lecturas nuevas, alertas, disparos de interbloqueo, secuencia y etapa.

use jiff::Timestamp;

use super::Plant;
use crate::equipment::EquipmentState;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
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
        self.advance_sequence(dt_s);
        self.advance_stage();
    }

    /// Un equipo encendido que deja de cumplir su interbloqueo queda bloqueado;
    /// cuando vuelve a cumplirlo pasa a apagado y el operador decide si enciende.
    fn trip_interlocks(&mut self) {
        let watched: Vec<(ElementId, EquipmentState)> = self
            .project
            .equipment
            .iter()
            .filter(|e| matches!(e.state, EquipmentState::On | EquipmentState::Blocked))
            .map(|e| (e.id.clone(), e.state))
            .collect();
        for (id, state) in watched {
            match (state, self.interlock_status(&id)) {
                (EquipmentState::On, Err(reason)) => {
                    self.set_state(&id, EquipmentState::Blocked);
                    self.emit(
                        id,
                        Severity::Warning,
                        EventKind::InterlockTripped { reason },
                    );
                }
                (EquipmentState::Blocked, Ok(())) => {
                    self.set_state(&id, EquipmentState::Off);
                    self.emit(id, Severity::Info, EventKind::InterlockCleared);
                }
                _ => {}
            }
        }
    }
}
