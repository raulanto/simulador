use brew_core::{ElementId, EquipmentState, Project, Readings};
use brew_sim::Simulation;

use crate::error::IoError;
use crate::traits::{ActuatorSink, SignalSource};

/// Driver del modo Prueba: los actuadores mueven el motor de simulación y los sensores
/// leen de él.
#[derive(Debug, Clone)]
pub struct SimDriver {
    sim: Simulation,
    /// Copia del plano con los estados que escribieron los actuadores.
    plant: Project,
}

impl SimDriver {
    pub fn new(project: &Project, seed: u64, dt_s: f64) -> Self {
        Self {
            sim: Simulation::new(project, seed, dt_s),
            plant: project.clone(),
        }
    }

    pub fn simulation(&self) -> &Simulation {
        &self.sim
    }

    pub fn simulation_mut(&mut self) -> &mut Simulation {
        &mut self.sim
    }

    /// Copia el plano y los estados de la planta; los recipientes nuevos empiezan vacíos.
    pub fn mirror(&mut self, project: &Project) {
        if project.equipment.len() != self.plant.equipment.len() {
            self.sim.sync_vessels(project);
        }
        self.plant.clone_from(project);
    }

    /// Un paso de simulación con lo último que escribieron los actuadores.
    pub fn step(&mut self) -> Readings {
        self.sim.step(&self.plant).clone()
    }
}

impl SignalSource for SimDriver {
    fn read(&mut self, sensor_id: &ElementId) -> Result<f64, IoError> {
        self.sim
            .readings()
            .get(sensor_id)
            .copied()
            .ok_or_else(|| IoError::NoReading(sensor_id.clone()))
    }
}

impl ActuatorSink for SimDriver {
    fn write(&mut self, equipment_id: &ElementId, state: EquipmentState) -> Result<(), IoError> {
        let e = self
            .plant
            .equipment_mut(equipment_id)
            .ok_or_else(|| IoError::UnknownEquipment(equipment_id.clone()))?;
        e.state = state;
        Ok(())
    }
}
