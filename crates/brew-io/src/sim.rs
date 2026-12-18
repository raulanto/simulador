use brew_core::event::{Event, EventKind, MaterialEvent};
use brew_core::{ElementId, EquipmentState, MaterialKind, Project, Readings};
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
    /// Primer evento que `absorb` no ha visto.
    seen: u64,
}

impl SimDriver {
    pub fn new(project: &Project, seed: u64, dt_s: f64) -> Self {
        Self {
            sim: Simulation::new(project, seed, dt_s),
            plant: project.clone(),
            seen: 0,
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

    /// Lleva al motor lo que el dominio echó en los recipientes: la malta que consumió un lote
    /// entra como grano en la olla de su línea de receta. Llamar después de `mirror`.
    pub fn absorb(&mut self, events: &[Event]) {
        let from = self.seen;
        for e in events.iter().filter(|e| e.seq >= from) {
            self.seen = e.seq + 1;
            let EventKind::Material(MaterialEvent::Consumed {
                quantity,
                into: Some(into),
                ..
            }) = &e.kind
            else {
                continue;
            };
            let inv = &self.plant.inventory;
            let malt = inv
                .lot(&e.source_id)
                .and_then(|l| inv.material(&l.material_id))
                .is_some_and(|m| m.kind == MaterialKind::Malt);
            if let (true, Some(v)) = (malt, self.sim.vessel_mut(into)) {
                v.grist_kg += quantity;
            }
        }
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
