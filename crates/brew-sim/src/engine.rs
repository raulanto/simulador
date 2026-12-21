//! El motor: un paso fijo aplica bombas, tomas, resistencias, intercambiador, glicol y
//! fermentación sobre los recipientes, y después muestrea los sensores con la ficha de su
//! tipo de instrumento (`sensors.rs`). La química del líquido está en `process.rs`.

use std::collections::BTreeMap;

use brew_core::sensor::diagnostic::diagnose;
use brew_core::{ElementId, EquipmentKind, EquipmentState, Project, Readings, SensorKind};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

mod pipe;

use pipe::{InPipe, PUMP_HEAD_PA, water};

use crate::flow::{self, PUMP_LPS, SUPPLY_LPS};
use crate::process::{condition, ferment, mash};
use crate::sensors::{Probe, measure};
use crate::vessel::{AMBIENT_C, Liquid, Vessel, WATER_CONDUCTIVITY, WATER_DENSITY, WATER_PH};

/// Paso por defecto, en s.
pub const DEFAULT_DT_S: f64 = 1.0;
/// Salida del intercambiador de placas con agua de red, en °C.
const HX_OUT_C: f64 = 20.0;
const GLYCOL_C: f64 = 0.0;
const GLYCOL_RATE: f64 = 2e-4;
/// Regulador del CO₂: sube la presión hasta este valor, en Pa.
const CO2_REGULATOR_PA: f64 = 150_000.0;
const CO2_PA_PER_S: f64 = 1_000.0;
/// Capacidad cuando el recipiente no tiene sensor de nivel, en L.
const DEFAULT_CAPACITY_L: f64 = 1000.0;

#[derive(Debug, Clone)]
pub struct Simulation {
    pub dt_s: f64,
    pub seed: u64,
    steps: u64,
    rng: ChaCha8Rng,
    vessels: BTreeMap<ElementId, Vessel>,
    /// Caudal de cada bomba en el último paso, L/s.
    flows: BTreeMap<ElementId, f64>,
    /// Temperatura de salida de cada intercambiador por el que pasó fluido.
    hx_out: BTreeMap<ElementId, f64>,
    /// Lo que pasó por cada tubería en este paso, y lo último que pasó (sin caudal).
    pipes: BTreeMap<ElementId, InPipe>,
    last_in_pipe: BTreeMap<ElementId, Liquid>,
    readings: Readings,
    /// Filtro T90, última lectura y deriva de cada sensor.
    probes: BTreeMap<ElementId, Probe>,
    /// Corriente del lazo 4–20 mA de cada sensor en la última lectura.
    currents: BTreeMap<ElementId, f64>,
}

impl Simulation {
    /// Recipientes vacíos a temperatura ambiente.
    pub fn new(project: &Project, seed: u64, dt_s: f64) -> Self {
        let mut sim = Self {
            dt_s,
            seed,
            steps: 0,
            rng: ChaCha8Rng::seed_from_u64(seed),
            vessels: BTreeMap::new(),
            flows: BTreeMap::new(),
            hx_out: BTreeMap::new(),
            pipes: BTreeMap::new(),
            last_in_pipe: BTreeMap::new(),
            readings: Readings::new(),
            probes: BTreeMap::new(),
            currents: BTreeMap::new(),
        };
        sim.sync_vessels(project);
        sim
    }

    /// Tiempo de simulación en s. Se calcula por pasos para no acumular error de redondeo.
    pub fn time_s(&self) -> f64 {
        self.steps as f64 * self.dt_s
    }

    pub fn vessel(&self, id: &ElementId) -> Option<&Vessel> {
        self.vessels.get(id)
    }

    pub fn vessel_mut(&mut self, id: &ElementId) -> Option<&mut Vessel> {
        self.vessels.get_mut(id)
    }

    pub fn flow(&self, pump: &ElementId) -> f64 {
        self.flows.get(pump).copied().unwrap_or(0.0)
    }

    pub fn readings(&self) -> &Readings {
        &self.readings
    }

    /// Corriente del lazo del sensor, en mA (NAMUR NE 43), si ya leyó.
    pub fn current_ma(&self, sensor: &ElementId) -> Option<f64> {
        self.currents.get(sensor).copied()
    }

    /// Agrega los recipientes nuevos del plano y quita los que ya no están.
    pub fn sync_vessels(&mut self, project: &Project) {
        self.vessels.retain(|id, _| project.equipment(id).is_some());
        for e in project
            .equipment
            .iter()
            .filter(|e| flow::holds_liquid(e.kind))
        {
            let capacity = project
                .sensors
                .iter()
                .find(|s| s.equipment_id == e.id && s.kind == SensorKind::Level)
                .map_or(DEFAULT_CAPACITY_L, |s| s.range.max);
            self.vessels
                .entry(e.id.clone())
                .or_insert_with(|| Vessel::empty(capacity));
        }
    }

    /// Avanza un paso con los estados de los equipos del proyecto y devuelve las lecturas.
    pub fn step(&mut self, project: &Project) -> &Readings {
        let dt = self.dt_s;
        self.steps += 1;
        self.flows.clear();
        self.hx_out.clear();
        self.pipes.clear();
        for e in project
            .equipment
            .iter()
            .filter(|e| e.state == EquipmentState::On)
        {
            match e.kind {
                EquipmentKind::Pump => self.pump(project, &e.id, dt),
                EquipmentKind::Valve if flow::is_supply(project, &e.id) => {
                    self.supply(project, &e.id, dt);
                }
                EquipmentKind::Heater => {
                    if let Some(v) = e
                        .mounted_on
                        .as_ref()
                        .and_then(|id| self.vessels.get_mut(id))
                    {
                        v.heat(e.power_w.unwrap_or(0.0), dt);
                    }
                }
                _ => {}
            }
        }
        for (id, v) in &mut self.vessels {
            let kind = project.equipment(id).map(|e| e.kind);
            if flow::glycol_cooled(project, id) {
                v.approach(GLYCOL_C, GLYCOL_RATE, dt);
            }
            v.lose_heat(dt);
            if v.volume_l > 0.0 {
                condition(v, dt);
                match kind {
                    Some(EquipmentKind::Tank) => mash(v, dt),
                    Some(EquipmentKind::Fermenter) => ferment(v, dt),
                    _ => {}
                }
            }
        }
        self.sample(project);
        &self.readings
    }

    fn pump(&mut self, project: &Project, pump: &ElementId, dt: f64) {
        let (Some(from), Some(path)) = (
            flow::upstream(project, pump),
            flow::downstream(project, pump),
        ) else {
            return;
        };
        let Some(src) = self.vessels.get_mut(&from) else {
            return;
        };
        let mut liquid = src.liquid();
        let moved = src.drain(PUMP_LPS * dt);
        let raw = liquid;
        if let Some(hx) = &path.through_hx {
            liquid.temp_c = liquid.temp_c.min(HX_OUT_C);
            if moved > 0.0 {
                self.hx_out.insert(hx.clone(), liquid.temp_c);
            }
        }
        if moved > 0.0 {
            for (pipe, cooled) in flow::route(project, pump) {
                let liquid = if cooled { liquid } else { raw };
                self.carry(pipe, moved / dt, PUMP_HEAD_PA, liquid);
            }
        }
        if let Some(dst) = self.vessels.get_mut(&path.to) {
            dst.pour(moved, liquid);
        }
        self.flows.insert(pump.clone(), moved / dt);
    }

    fn supply(&mut self, project: &Project, valve: &ElementId, dt: f64) {
        let Some(path) = flow::downstream(project, valve) else {
            return;
        };
        let Some(dst) = self.vessels.get_mut(&path.to) else {
            return;
        };
        if path.port.starts_with("co2") {
            dst.pressure_pa = (dst.pressure_pa + CO2_PA_PER_S * dt).min(CO2_REGULATOR_PA);
        } else {
            dst.fill(SUPPLY_LPS * dt, AMBIENT_C, WATER_DENSITY);
            for (pipe, _) in flow::route(project, valve) {
                self.carry(pipe, SUPPLY_LPS, 0.0, water());
            }
        }
    }

    /// El elemento de cada sensor sigue al proceso en cada paso (filtro T90); el sensor
    /// lee según su período y entre lecturas conserva la última.
    fn sample(&mut self, project: &Project) {
        self.probes.retain(|id, _| project.sensor(id).is_some());
        for s in &project.sensors {
            let instrument = s
                .instrument
                .as_ref()
                .and_then(|id| project.instruments.iter().find(|i| &i.id == id));
            let truth = match &s.pipe {
                Some(m) => self.pipe_truth(s.kind, &m.connection_id),
                None => self.truth(s.kind, &s.equipment_id),
            };
            let probe = self.probes.entry(s.id.clone()).or_default();
            let seen = probe.follow(truth, instrument.map_or(0.0, |i| i.response_s), self.dt_s);
            let every = (s.period_s / self.dt_s).round().max(1.0) as u64;
            let due = self.steps.is_multiple_of(every) || !self.readings.contains_key(&s.id);
            if !due {
                continue;
            }
            let value = measure(s, instrument, seen, probe, self.dt_s, &mut self.rng);
            if let Some(ma) = diagnose(value, s.range, s.fault, true).ma {
                self.currents.insert(s.id.clone(), ma);
            }
            self.readings.insert(s.id.clone(), value);
        }
    }

    /// El valor real que ve un sensor de la variable `kind` montado en `on`.
    fn truth(&self, kind: SensorKind, on: &ElementId) -> f64 {
        let v = self.vessels.get(on);
        match kind {
            SensorKind::Temperature => v
                .map(|v| v.temp_c)
                .or_else(|| self.hx_out.get(on).copied())
                .unwrap_or(AMBIENT_C),
            SensorKind::Level => v.map_or(0.0, |v| v.volume_l),
            SensorKind::Pressure => v.map_or(0.0, |v| v.pressure_pa),
            SensorKind::Density => v.map_or(WATER_DENSITY, |v| v.density),
            SensorKind::Flow => self.flow(on),
            SensorKind::Ph => v.map_or(WATER_PH, |v| v.ph),
            SensorKind::DissolvedOxygen => v.map_or(0.0, |v| v.oxygen_mg_l),
            SensorKind::Conductivity => v.map_or(WATER_CONDUCTIVITY, |v| v.conductivity),
            SensorKind::Co2 => v.map_or(0.0, |v| v.co2_g_l),
            SensorKind::Turbidity => v.map_or(0.0, |v| v.turbidity),
        }
    }
}
