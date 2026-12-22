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
        self.sim.advance(plant, real_s) || polled
    }

    pub fn toggle_running(&mut self) {
        self.sim.running = !self.sim.running;
    }

    pub fn set_speed(&mut self, speed: Speed) {
        self.sim.speed = speed;
    }

    /// Recipientes vacíos, tiempo en cero y la planta en E0; el plano y la bitácora quedan.
    pub fn reset_simulation(&mut self) {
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
            self.sim.step(plant);
        }
    }
}
