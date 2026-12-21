//! Lo que pasa por cada tubería en un paso (caudal, presión, velocidad, Reynolds y pérdida) y
//! lo que retiene: el líquido de la línea, que se renueva con el caudal (retardo de tránsito) y
//! se enfría o calienta hacia el ambiente por U·A·ΔT según el aislamiento.

use brew_core::piping::Insulation;
use brew_core::{ElementId, Project, SensorKind};

use super::Simulation;
use crate::vessel::{Liquid, WATER_CONDUCTIVITY, WATER_DENSITY, WATER_PH, WATER_TURBIDITY};

/// Presión manométrica en una tubería sin datos de bomba ni de línea, Pa (modelo de juguete).
pub(super) const PUMP_HEAD_PA: f64 = 50_000.0;
/// Coeficiente global de pérdida al ambiente, W/(m²·K): tubo desnudo y aislado.
const U_BARE: f64 = 10.0;
const U_INSULATED: f64 = 1.0;
const SPECIFIC_HEAT: f64 = 4186.0;

/// Lo que pasa por una tubería en un paso.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PipeState {
    /// Caudal que entra, L/s.
    pub lps: f64,
    /// Presión manométrica a la entrada, Pa.
    pub pressure_pa: f64,
    pub velocity: f64,
    pub reynolds: f64,
    /// Caída de presión de la línea, Pa (fricción, accesorios y desnivel).
    pub dp_pa: f64,
    /// Volumen retenido, L, y tiempo de tránsito, s.
    pub volume_l: f64,
    pub transit_s: f64,
}

/// Lo retenido en una línea.
#[derive(Debug, Clone, Copy)]
pub(super) struct Held {
    pub liquid: Liquid,
    pub volume_l: f64,
}

/// Mezcla `b` en `a` en la fracción `f` (0 nada, 1 todo `b`).
pub(super) fn mix(a: Liquid, b: Liquid, f: f64) -> Liquid {
    let f = f.clamp(0.0, 1.0);
    let m = |x: f64, y: f64| x + (y - x) * f;
    Liquid {
        temp_c: m(a.temp_c, b.temp_c),
        density: m(a.density, b.density),
        ph: m(a.ph, b.ph),
        oxygen_mg_l: m(a.oxygen_mg_l, b.oxygen_mg_l),
        co2_g_l: m(a.co2_g_l, b.co2_g_l),
        conductivity: m(a.conductivity, b.conductivity),
        turbidity: m(a.turbidity, b.turbidity),
    }
}

impl Simulation {
    /// Pasa `litres` de `inlet` por la línea: sale primero lo retenido y la línea se queda con lo
    /// que entró. Devuelve lo que sale. Una línea sin volumen conocido no retrasa nada.
    pub(super) fn push_through(
        &mut self,
        pipe: &ElementId,
        state: PipeState,
        litres: f64,
        inlet: Liquid,
    ) -> Liquid {
        let held = self.held.entry(pipe.clone()).or_insert(Held {
            liquid: water(self.ambient_c),
            volume_l: state.volume_l,
        });
        held.volume_l = state.volume_l;
        let out = if held.volume_l <= 0.0 || litres >= held.volume_l {
            mix(held.liquid, inlet, 1.0 - held.volume_l / litres.max(1e-12))
        } else {
            held.liquid
        };
        let renewed = if held.volume_l <= 0.0 {
            1.0
        } else {
            litres / held.volume_l
        };
        held.liquid = mix(held.liquid, inlet, renewed);
        self.pipes.insert(
            pipe.clone(),
            InPipe {
                state,
                liquid: inlet,
            },
        );
        out
    }

    /// Lo retenido en cada línea se acerca al ambiente: U·A·ΔT con el área exterior.
    pub(super) fn cool_pipes(&mut self, project: &Project, dt: f64) {
        for c in &project.connections {
            let (Some(held), Some(data)) = (self.held.get_mut(&c.id), project.line_data(c)) else {
                continue;
            };
            if held.volume_l <= 0.0 {
                continue;
            }
            let u = if data.insulation == Insulation::None {
                U_BARE
            } else {
                U_INSULATED
            };
            let area = std::f64::consts::PI * data.line.d_m * data.line.length_m;
            let heat_capacity = held.volume_l / 1000.0 * held.liquid.density * SPECIFIC_HEAT;
            let k = (u * area / heat_capacity * dt).min(1.0);
            held.liquid.temp_c += (self.ambient_c - held.liquid.temp_c) * k;
        }
    }

    /// Caudal real en una tubería, L/s (0 si nada pasó en este paso).
    pub fn pipe_flow(&self, pipe: &ElementId) -> f64 {
        self.pipes.get(pipe).map_or(0.0, |p| p.state.lps)
    }

    /// Hidráulica de la línea en el último paso (todo en 0 sin caudal).
    pub fn pipe_state(&self, pipe: &ElementId) -> PipeState {
        self.pipes.get(pipe).map(|p| p.state).unwrap_or_default()
    }

    /// Temperatura de lo que retiene la línea, °C.
    pub fn pipe_temp_c(&self, pipe: &ElementId) -> f64 {
        self.held
            .get(pipe)
            .map_or(self.ambient_c, |h| h.liquid.temp_c)
    }

    /// Lo que ve un sensor en una tubería: el fluido que pasa; sin caudal, lo retenido (o agua
    /// de red a temperatura ambiente) a presión 0.
    pub(super) fn pipe_truth(&self, kind: SensorKind, pipe: &ElementId) -> f64 {
        let now = self.pipes.get(pipe);
        let l = now
            .map(|p| p.liquid)
            .or_else(|| self.held.get(pipe).map(|h| h.liquid))
            .unwrap_or_else(|| water(self.ambient_c));
        match kind {
            SensorKind::Flow => now.map_or(0.0, |p| p.state.lps),
            SensorKind::Pressure => now.map_or(0.0, |p| p.state.pressure_pa),
            SensorKind::Level => 0.0,
            SensorKind::Temperature => l.temp_c,
            SensorKind::Density => l.density,
            SensorKind::Ph => l.ph,
            SensorKind::DissolvedOxygen => l.oxygen_mg_l,
            SensorKind::Conductivity => l.conductivity,
            SensorKind::Co2 => l.co2_g_l,
            SensorKind::Turbidity => l.turbidity,
        }
    }
}

/// Lo que pasa por una tubería en un paso.
#[derive(Debug, Clone, Copy)]
pub(super) struct InPipe {
    state: PipeState,
    liquid: Liquid,
}

/// Agua de red a temperatura ambiente, saturada de aire.
pub(super) fn water(ambient_c: f64) -> Liquid {
    Liquid {
        temp_c: ambient_c,
        density: WATER_DENSITY,
        ph: WATER_PH,
        oxygen_mg_l: brew_core::units::display::oxygen_saturation(ambient_c),
        co2_g_l: 0.0,
        conductivity: WATER_CONDUCTIVITY,
        turbidity: WATER_TURBIDITY,
    }
}
