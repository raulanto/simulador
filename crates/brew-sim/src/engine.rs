//! El motor: un paso fijo aplica bombas, tomas, resistencias, intercambiador, glicol y
//! fermentación sobre los recipientes, y después muestrea los sensores.

use std::collections::BTreeMap;

use brew_core::{ElementId, EquipmentKind, EquipmentState, Project, Readings, SensorKind};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::flow::{self, PUMP_LPS, SUPPLY_LPS};
use crate::sensors::measure;
use crate::vessel::{AMBIENT_C, Vessel, WATER_DENSITY};

/// Paso por defecto, en s.
pub const DEFAULT_DT_S: f64 = 1.0;
/// Salida del intercambiador de placas con agua de red, en °C.
const HX_OUT_C: f64 = 20.0;
const GLYCOL_C: f64 = 0.0;
const GLYCOL_RATE: f64 = 2e-4;
/// Regulador del CO₂: sube la presión hasta este valor, en Pa.
const CO2_REGULATOR_PA: f64 = 150_000.0;
const CO2_PA_PER_S: f64 = 1_000.0;
/// Densidad final y velocidad de la fermentación a 20 °C, por s.
const FINAL_DENSITY: f64 = 1010.0;
const FERMENT_RATE: f64 = 2e-5;
/// Conversión del macerado: rango de temperatura, densidad del mosto y velocidad, por s.
const MASH_RANGE_C: (f64, f64) = (62.0, 72.0);
const WORT_DENSITY: f64 = 1050.0;
const MASH_RATE: f64 = 1.5e-3;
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
    readings: Readings,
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
            readings: Readings::new(),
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
        let (temp, density) = (src.temp_c, src.density);
        let moved = src.drain(PUMP_LPS * dt);
        let temp = match &path.through_hx {
            Some(hx) => {
                let out = temp.min(HX_OUT_C);
                if moved > 0.0 {
                    self.hx_out.insert(hx.clone(), out);
                }
                out
            }
            None => temp,
        };
        if let Some(dst) = self.vessels.get_mut(&path.to) {
            dst.fill(moved, temp, density);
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
        }
    }

    /// Cada sensor lee según su período; entre lecturas conserva la última.
    fn sample(&mut self, project: &Project) {
        for s in &project.sensors {
            let every = (s.period_s / self.dt_s).round().max(1.0) as u64;
            let due = self.steps.is_multiple_of(every) || !self.readings.contains_key(&s.id);
            if !due {
                continue;
            }
            let v = self.vessels.get(&s.equipment_id);
            let truth = match s.kind {
                SensorKind::Temperature => v
                    .map(|v| v.temp_c)
                    .or_else(|| self.hx_out.get(&s.equipment_id).copied())
                    .unwrap_or(AMBIENT_C),
                SensorKind::Level => v.map_or(0.0, |v| v.volume_l),
                SensorKind::Pressure => v.map_or(0.0, |v| v.pressure_pa),
                SensorKind::Density => v.map_or(WATER_DENSITY, |v| v.density),
                SensorKind::Flow => self.flow(&s.equipment_id),
            };
            let value = measure(s, truth, &mut self.rng);
            self.readings.insert(s.id.clone(), value);
        }
    }
}

/// shortcut: el macerado convierte en cualquier olla que esté entre 62 y 72 °C; no hay malta
/// ni receta hasta la fase 1d.
fn mash(v: &mut Vessel, dt: f64) {
    if (MASH_RANGE_C.0..=MASH_RANGE_C.1).contains(&v.temp_c) && v.density < WORT_DENSITY {
        v.density += (WORT_DENSITY - v.density) * (MASH_RATE * dt).min(1.0);
    }
}

/// La levadura baja la densidad hacia la final; más rápido con calor, nada bajo 8 °C.
fn ferment(v: &mut Vessel, dt: f64) {
    let activity = ((v.temp_c - 8.0) / 12.0).clamp(0.0, 1.5);
    if v.density > FINAL_DENSITY {
        v.density -= (v.density - FINAL_DENSITY) * (FERMENT_RATE * activity * dt).min(1.0);
    }
}
