//! Lo que pasa por cada tubería en un paso (caudal, presión y el líquido) y lo que ve un
//! sensor montado en ella; sin caudal, lo último que pasó o agua de red a temperatura ambiente.

use brew_core::{ElementId, SensorKind};

use super::Simulation;
use crate::vessel::{
    AMBIENT_C, Liquid, WATER_CONDUCTIVITY, WATER_DENSITY, WATER_PH, WATER_TURBIDITY,
};

/// Presión manométrica en una tubería con la bomba en marcha, Pa (modelo de juguete).
pub(super) const PUMP_HEAD_PA: f64 = 50_000.0;

/// Lo que pasa por una tubería: caudal en L/s, presión en Pa y el líquido.
#[derive(Debug, Clone, Copy)]
pub(super) struct InPipe {
    lps: f64,
    pressure_pa: f64,
    liquid: Liquid,
}

impl Simulation {
    pub(super) fn carry(&mut self, pipe: ElementId, lps: f64, pressure_pa: f64, liquid: Liquid) {
        self.last_in_pipe.insert(pipe.clone(), liquid);
        self.pipes.insert(
            pipe,
            InPipe {
                lps,
                pressure_pa,
                liquid,
            },
        );
    }

    /// Caudal real en una tubería, L/s (0 si nada pasó en este paso).
    pub fn pipe_flow(&self, pipe: &ElementId) -> f64 {
        self.pipes.get(pipe).map_or(0.0, |p| p.lps)
    }

    /// Lo que ve un sensor en una tubería: el fluido que pasa; sin caudal, lo último que pasó
    /// (o agua de red a temperatura ambiente) a presión 0.
    pub(super) fn pipe_truth(&self, kind: SensorKind, pipe: &ElementId) -> f64 {
        let now = self.pipes.get(pipe);
        let l = now
            .map(|p| p.liquid)
            .or_else(|| self.last_in_pipe.get(pipe).copied())
            .unwrap_or_else(water);
        match kind {
            SensorKind::Flow => now.map_or(0.0, |p| p.lps),
            SensorKind::Pressure => now.map_or(0.0, |p| p.pressure_pa),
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

/// Agua de red a temperatura ambiente, saturada de aire.
pub(super) fn water() -> Liquid {
    Liquid {
        temp_c: AMBIENT_C,
        density: WATER_DENSITY,
        ph: WATER_PH,
        oxygen_mg_l: brew_core::units::display::oxygen_saturation(AMBIENT_C),
        co2_g_l: 0.0,
        conductivity: WATER_CONDUCTIVITY,
        turbidity: WATER_TURBIDITY,
    }
}
