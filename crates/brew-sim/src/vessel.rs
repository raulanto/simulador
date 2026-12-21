//! Un recipiente: volumen, temperatura, densidad, presión y química del líquido (pH, oxígeno
//! y CO₂ disueltos, conductividad y turbidez), con su balance de calor.

/// Temperatura del ambiente y del agua de red por defecto, en °C; la del proyecto está en
/// `Settings::simulation.ambient_c`.
pub const AMBIENT_C: f64 = 18.0;
pub const WATER_DENSITY: f64 = 998.0;
/// Agua de red: pH, conductividad en µS/cm y turbidez en NTU.
pub const WATER_PH: f64 = 7.5;
pub const WATER_CONDUCTIVITY: f64 = 400.0;
pub const WATER_TURBIDITY: f64 = 0.5;
/// Calor específico del agua, J/(kg·K), y calor latente de evaporación, J/kg.
const SPECIFIC_HEAT: f64 = 4186.0;
const LATENT_HEAT: f64 = 2.26e6;
/// Pérdida al ambiente, fracción de la diferencia por segundo.
const LOSS_PER_S: f64 = 2e-5;
const BOIL_C: f64 = 100.0;

/// Las propiedades de un líquido que pasa de un recipiente a otro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Liquid {
    pub temp_c: f64,
    pub density: f64,
    pub ph: f64,
    pub oxygen_mg_l: f64,
    pub co2_g_l: f64,
    pub conductivity: f64,
    pub turbidity: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Vessel {
    pub volume_l: f64,
    pub capacity_l: f64,
    pub temp_c: f64,
    /// kg/m³: 998 el agua, alrededor de 1050 el mosto.
    pub density: f64,
    /// Presión manométrica en Pa.
    pub pressure_pa: f64,
    /// Malta molida sin convertir, en kg. La pone el lote al consumirla en E2.
    pub grist_kg: f64,
    pub ph: f64,
    /// Oxígeno disuelto, mg/L.
    pub oxygen_mg_l: f64,
    /// CO₂ disuelto, g/L.
    pub co2_g_l: f64,
    /// Conductividad referida a 25 °C, µS/cm.
    pub conductivity: f64,
    /// Turbidez, NTU.
    pub turbidity: f64,
}

impl Vessel {
    pub fn empty(capacity_l: f64) -> Self {
        Self {
            volume_l: 0.0,
            capacity_l,
            temp_c: AMBIENT_C,
            density: WATER_DENSITY,
            pressure_pa: 0.0,
            grist_kg: 0.0,
            ph: WATER_PH,
            oxygen_mg_l: 0.0,
            co2_g_l: 0.0,
            conductivity: WATER_CONDUCTIVITY,
            turbidity: WATER_TURBIDITY,
        }
    }

    fn mass_kg(&self) -> f64 {
        self.volume_l * self.density / 1000.0
    }

    /// Mezcla un volumen entrante con su temperatura y densidad; lo que no cabe se derrama.
    /// Lo demás llega como agua de red, saturada de aire a su temperatura.
    pub fn fill(&mut self, liters: f64, temp_c: f64, density: f64) {
        let water = Liquid {
            temp_c,
            density,
            ph: WATER_PH,
            oxygen_mg_l: brew_core::units::display::oxygen_saturation(temp_c),
            co2_g_l: 0.0,
            conductivity: WATER_CONDUCTIVITY,
            turbidity: WATER_TURBIDITY,
        };
        self.pour(liters, water);
    }

    /// Lo que lleva un litro que sale de este recipiente.
    pub fn liquid(&self) -> Liquid {
        Liquid {
            temp_c: self.temp_c,
            density: self.density,
            ph: self.ph,
            oxygen_mg_l: self.oxygen_mg_l,
            co2_g_l: self.co2_g_l,
            conductivity: self.conductivity,
            turbidity: self.turbidity,
        }
    }

    /// Mezcla por volumen (el pH se promedia: una aproximación aceptable entre líquidos de pH
    /// parecido). Lo que no cabe se derrama.
    pub fn pour(&mut self, liters: f64, l: Liquid) {
        let liters = liters.min(self.capacity_l - self.volume_l).max(0.0);
        let total = self.volume_l + liters;
        if total <= 0.0 {
            return;
        }
        let mix = |a: f64, b: f64| (a * self.volume_l + b * liters) / total;
        self.temp_c = mix(self.temp_c, l.temp_c);
        self.density = mix(self.density, l.density);
        self.ph = mix(self.ph, l.ph);
        self.oxygen_mg_l = mix(self.oxygen_mg_l, l.oxygen_mg_l);
        self.co2_g_l = mix(self.co2_g_l, l.co2_g_l);
        self.conductivity = mix(self.conductivity, l.conductivity);
        self.turbidity = mix(self.turbidity, l.turbidity);
        self.volume_l = total;
    }

    /// Saca hasta `liters`; devuelve lo que salió.
    pub fn drain(&mut self, liters: f64) -> f64 {
        let out = liters.min(self.volume_l).max(0.0);
        self.volume_l -= out;
        out
    }

    /// Aporta `watts` durante `dt_s`. En ebullición el calor sobrante evapora agua.
    pub fn heat(&mut self, watts: f64, dt_s: f64) {
        let mass = self.mass_kg();
        if mass < 0.5 {
            return; // shortcut: en seco no se modela el daño de la resistencia, lo impide el interbloqueo.
        }
        let joules = watts * dt_s;
        let to_boil = (BOIL_C - self.temp_c).max(0.0) * mass * SPECIFIC_HEAT;
        if joules <= to_boil {
            self.temp_c += joules / (mass * SPECIFIC_HEAT);
        } else {
            self.temp_c = BOIL_C;
            self.volume_l = (self.volume_l - (joules - to_boil) / LATENT_HEAT).max(0.0);
        }
    }

    /// Acerca la temperatura a `target_c` con una fracción `rate` de la diferencia por segundo.
    pub fn approach(&mut self, target_c: f64, rate: f64, dt_s: f64) {
        self.temp_c += (target_c - self.temp_c) * (rate * dt_s).min(1.0);
    }

    pub fn lose_heat(&mut self, ambient_c: f64, dt_s: f64) {
        self.approach(ambient_c, LOSS_PER_S, dt_s);
    }

    /// El mismo recipiente vacío a otra temperatura.
    pub fn at(mut self, temp_c: f64) -> Self {
        self.temp_c = temp_c;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heater_warms_by_energy_balance_and_boils_off() {
        let mut v = Vessel::empty(60.0);
        v.fill(40.0, 18.0, WATER_DENSITY);
        // 5500 W durante 600 s sobre ~39,9 kg: ~19,7 K.
        v.heat(5500.0, 600.0);
        assert!((v.temp_c - 37.75).abs() < 0.1, "{}", v.temp_c);
        v.heat(5500.0, 10_000.0);
        assert_eq!(v.temp_c, 100.0);
        assert!(v.volume_l < 40.0);
    }

    #[test]
    fn fill_mixes_and_spills_over_capacity() {
        let mut v = Vessel::empty(50.0);
        v.fill(20.0, 80.0, WATER_DENSITY);
        v.fill(40.0, 20.0, WATER_DENSITY);
        assert_eq!(v.volume_l, 50.0);
        assert!((v.temp_c - 44.0).abs() < 1e-9, "solo entran 30 L");
        assert_eq!(v.drain(80.0), 50.0);
    }
}
