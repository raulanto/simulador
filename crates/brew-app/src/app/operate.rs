//! Acciones de operación: simulación, equipos y secuencias. Todo cambio del dominio es un `Command`.

use brew_core::{
    Command, Condition, EditCommand, ElementId, EquipmentState, OnFail, Sequence, Step, StepAction,
};
use brew_sim::Speed;

use super::PlantWindow;
use super::session::SimSession;

impl PlantWindow {
    /// Lo llama el temporizador de la ventana. Devuelve si hay que repintar.
    pub fn advance(&mut self, real_s: f64) -> bool {
        let Ok(plant) = &mut self.plant else {
            return false;
        };
        self.sim.advance(plant, real_s)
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

    pub fn pick_sequence(&mut self, id: ElementId) {
        self.sequence = Some(id);
    }

    /// La secuencia elegida en el panel, o la primera del proyecto.
    pub fn current_sequence(&self) -> Option<&Sequence> {
        let plant = self.plant.as_ref().ok()?;
        let chosen = self
            .sequence
            .as_ref()
            .and_then(|id| plant.project.sequence(id));
        chosen.or_else(|| plant.project.sequences.first())
    }

    /// Cambia la secuencia elegida con `f` y la guarda (se puede deshacer).
    pub fn change_sequence(&mut self, f: impl FnOnce(&mut Sequence)) {
        let Some(mut sequence) = self.current_sequence().cloned() else {
            return;
        };
        f(&mut sequence);
        self.edit(EditCommand::SetSequence { sequence });
    }

    pub fn new_sequence(&mut self) {
        let Ok(plant) = &self.plant else { return };
        let n = (1..)
            .find(|n| {
                plant
                    .project
                    .sequence(&ElementId::new(format!("sq-{n:03}")))
                    .is_none()
            })
            .unwrap_or(1);
        let sequence = Sequence {
            id: ElementId::new(format!("sq-{n:03}")),
            name: format!("Secuencia {n}"),
            steps: Vec::new(),
        };
        self.sequence = Some(sequence.id.clone());
        self.edit(EditCommand::SetSequence { sequence });
    }

    /// Agrega un paso que enciende o apaga el equipo elegido en el plano.
    pub fn add_switch_step(&mut self, turn_on: bool) {
        let Some(id) = self.selected.clone() else {
            self.status = Some("Elige un equipo en el plano para el paso".into());
            return;
        };
        let verb = if turn_on { "Encender" } else { "Apagar" };
        self.change_sequence(|s| {
            s.steps.push(Step {
                label: format!("{verb} {}", id.0.to_uppercase()),
                actions: vec![StepAction {
                    equipment_id: id,
                    turn_on,
                }],
                advance: Vec::new(),
                timeout_s: 0.0,
                on_fail: OnFail::Stop,
            })
        });
    }

    pub fn add_wait_step(&mut self, seconds: f64) {
        self.change_sequence(|s| {
            s.steps.push(Step {
                label: format!("Esperar {seconds:.0} s"),
                actions: Vec::new(),
                advance: vec![Condition::ElapsedAtLeast { seconds }],
                timeout_s: 0.0,
                on_fail: OnFail::Stop,
            })
        });
    }
}

/// Siguiente acción si falla, en ciclo.
pub fn next_on_fail(on_fail: OnFail) -> OnFail {
    match on_fail {
        OnFail::Stop => OnFail::Skip,
        OnFail::Skip => OnFail::AskOperator,
        OnFail::AskOperator => OnFail::Stop,
    }
}
