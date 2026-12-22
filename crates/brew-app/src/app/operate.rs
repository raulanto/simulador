//! Acciones de operación: simulación, equipos y secuencias. Todo cambio del dominio es un `Command`.

use brew_core::{Command, ElementId, EquipmentState};
use brew_sim::Speed;

use super::PlantWindow;
use super::session::SimSession;

impl PlantWindow {
    /// Lo llama el temporizador de la ventana. Devuelve si hay que repintar.
    pub fn advance(&mut self, real_s: f64) -> bool {
        let polled = self.poll_experiment();
        let Ok(plant) = &mut self.plant else {
            return polled;
        };
        let ran = self.sim.advance(plant, real_s, &mut self.history);
        if let Some(e) = self.history.take_error() {
            self.status = Some(format!("El historial no se pudo escribir: {e}"));
        }
        ran || polled
    }

    pub fn toggle_running(&mut self) {
        self.sim.running = !self.sim.running;
    }

    pub fn set_speed(&mut self, speed: Speed) {
        self.sim.speed = speed;
    }

    /// Recipientes vacíos, tiempo en cero y la planta en E0; el plano y la bitácora quedan.
    pub fn reset_simulation(&mut self) {
        self.close_run();
        self.run(Command::ResetSimulation);
        if let Ok(plant) = &self.plant {
            self.sim = SimSession::new(&plant.project);
        }
    }

    pub fn toggle_equipment(&mut self, id: ElementId, state: EquipmentState) {
        let equipment_id = id;
        self.run(match state {
            EquipmentState::On | EquipmentState::Pending => Command::TurnOff { equipment_id },
            EquipmentState::Fault => Command::ResetFault { equipment_id },
            _ => Command::TurnOn { equipment_id },
        });
    }

    pub fn show_trend(&mut self, sensor: ElementId) {
        self.chart = Some(sensor);
    }
}

impl PlantWindow {
    /// Avanza la simulación un paso de `dt` con la simulación detenida.
    pub fn step_once(&mut self) {
        if let Ok(plant) = &mut self.plant
            && plant.project.mode != brew_core::Mode::Real
        {
            self.sim.step(plant, &mut self.history);
            self.history.flush();
        }
    }
}

impl PlantWindow {
    /// Cierra la corrida del historial con su reporte, y purga lo vencido (ADR 0009).
    /// Pausa o reanuda la grabación; pausar cierra la corrida (al reanudar empieza otra).
    pub fn history_set_recording(&mut self, on: bool) {
        if !on {
            self.close_run();
        }
        self.history.paused = !on;
    }

    /// Cierra como interrumpidas las corridas que quedaron abiertas en la base.
    pub fn close_dangling_runs(&mut self) {
        let Some(db) = &self.db else { return };
        if let Ok(n @ 1..) = db.ws.borrow().close_interrupted(&db.project_id) {
            self.status = Some(format!(
                "{n} corrida(s) quedaron abiertas por un cierre inesperado: se marcaron interrumpidas."
            ));
        }
    }

    pub fn close_run(&mut self) {
        let Ok(plant) = &self.plant else { return };
        if self.history.recording().is_none() {
            return;
        }
        self.history.close(plant, self.sim.time_s());
        if let Some(db) = &self.db {
            let now = jiff::Timestamp::now().as_millisecond();
            let s = &plant.project.settings.history;
            if let Err(e) = db.ws.borrow_mut().purge(&db.project_id, s, now) {
                self.status = Some(format!("No se pudo purgar el historial: {e}"));
            }
        }
    }
}
