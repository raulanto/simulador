use std::collections::{BTreeMap, BTreeSet};

use brew_core::event::{Event, EventKind, MaterialEvent, PackagingEvent};
use brew_core::sensor::diagnostic::diagnose;
use brew_core::{ElementId, EquipmentState, MaterialKind, Project, Readings};
use brew_sim::Simulation;
use jiff::Timestamp;

use crate::link::Link;
use crate::receiver::{Receiver, Track};
use crate::sample::Sample;

use crate::error::IoError;
use crate::traits::{ActuatorSink, SignalSource};

/// Inicio UTC de la simulación si nadie lo fija: 2026-01-01T00:00:00Z.
const DEFAULT_EPOCH_S: i64 = 1_767_225_600;

/// Driver del modo Prueba: los actuadores mueven el motor de simulación y los sensores
/// leen de él. Cada lectura nueva sale como `Sample` (marca UTC y secuencia); la de un sensor
/// con red simulada (`SensorSim::networked`) pasa por `Link` y el valor que ve la planta es el
/// último que llegó al receptor.
#[derive(Debug, Clone)]
pub struct SimDriver {
    sim: Simulation,
    /// Copia del plano con los estados que escribieron los actuadores.
    plant: Project,
    /// Primer evento que `absorb` no ha visto.
    seen: u64,
    epoch: Timestamp,
    seqs: BTreeMap<ElementId, u64>,
    link: Link,
    receiver: Receiver,
    /// Las muestras que tomaron los sensores en el último paso, para publicarlas.
    samples: Vec<Sample>,
}

impl SimDriver {
    pub fn new(project: &Project, seed: u64, dt_s: f64) -> Self {
        Self {
            sim: Simulation::new(project, seed, dt_s),
            plant: project.clone(),
            seen: 0,
            epoch: Timestamp::from_second(DEFAULT_EPOCH_S).unwrap_or_default(),
            seqs: BTreeMap::new(),
            link: Link::new(seed),
            receiver: Receiver::default(),
            samples: Vec::new(),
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
        // Solo lo que lee el motor, y solo si cambió: comparar no pide memoria y copiar el
        // proyecto entero en cada paso era más de la mitad del tiempo de la simulación.
        let p = &mut self.plant;
        p.mode = project.mode;
        macro_rules! sync {
            ($($f:ident),*) => {$(
                if p.$f != project.$f {
                    p.$f.clone_from(&project.$f);
                }
            )*};
        }
        sync!(
            equipment,
            sensors,
            connections,
            settings,
            instruments,
            catalog,
            pipe_classes,
            electrical
        );
        // Las existencias solo cambian con movimientos nuevos (se agregan, nunca se editan).
        if p.inventory.movements().len() != project.inventory.movements().len() {
            p.inventory.clone_from(&project.inventory);
        }
    }

    /// Lleva al motor lo que el dominio echó en los recipientes: la malta que consumió un lote
    /// entra como grano en la olla de su línea de receta, y lo envasado sale del tanque de
    /// origen. Llamar después de `mirror`.
    pub fn absorb(&mut self, events: &[Event]) {
        let from = self.seen;
        // Los eventos van en orden de `seq`: saltar lo visto sin recorrer toda la bitácora.
        let start = events.partition_point(|e| e.seq < from);
        for e in &events[start..] {
            self.seen = e.seq + 1;
            // Lo que la línea de envasado sacó del tanque de origen (ADR 0013).
            if let EventKind::Packaging(PackagingEvent::Drawn { liters }) = &e.kind {
                if let Some(v) = self.sim.vessel_mut(&e.source_id) {
                    v.drain(*liters);
                }
                continue;
            }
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

    /// Fija el inicio UTC al que se suma el tiempo de simulación en las marcas.
    pub fn set_epoch(&mut self, epoch: Timestamp) {
        self.epoch = epoch;
    }

    /// Tiempo de simulación en ms.
    pub fn now_ms(&self) -> i64 {
        (self.sim.time_s() * 1000.0).round() as i64
    }

    /// Un paso de simulación con lo último que escribieron los actuadores.
    pub fn step(&mut self) -> Readings {
        let mut readings = self.sim.step(&self.plant).clone();
        let now = self.now_ms();
        let at =
            Timestamp::from_millisecond(self.epoch.as_millisecond() + now).unwrap_or(self.epoch);
        self.samples.clear();
        let fresh: BTreeSet<&ElementId> = self.sim.fresh().iter().collect();
        for s in self.plant.sensors.iter().filter(|s| fresh.contains(&s.id)) {
            let (id, Some(value)) = (&s.id, readings.get(&s.id).copied()) else {
                continue;
            };
            let seq = self.seqs.entry(id.clone()).or_default();
            *seq += 1;
            let sample = Sample {
                sensor_id: id.clone(),
                tag: s.tag.clone(),
                seq: *seq,
                at,
                value,
                ucum: s.unit.ucum(),
                status: diagnose(value, s.range, s.fault, false).status,
            };
            self.samples.push(sample.clone());
            if s.sim.networked() {
                self.link.send(sample, &s.sim, now);
            } else {
                self.receiver.accept(sample, now);
            }
        }
        for sample in self.link.deliver(now) {
            self.receiver.accept(sample, now);
        }
        let ids: BTreeSet<&ElementId> = self.plant.sensors.iter().map(|s| &s.id).collect();
        self.receiver.retain(|id| ids.contains(id));
        for s in self.plant.sensors.iter().filter(|s| s.sim.networked()) {
            match self.receiver.track(&s.id).and_then(|t| t.last.as_ref()) {
                Some(last) => readings.insert(s.id.clone(), last.value),
                None => readings.remove(&s.id),
            };
        }
        readings
    }

    /// Las muestras del último paso, tal como salieron de los transmisores.
    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }

    /// Lo que sabe el receptor de un sensor: última muestra, perdidas, desorden.
    pub fn track(&self, sensor_id: &ElementId) -> Option<&Track> {
        self.receiver.track(sensor_id)
    }

    /// Muestras en camino por la red simulada.
    pub fn in_flight(&self) -> usize {
        self.link.in_flight()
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
