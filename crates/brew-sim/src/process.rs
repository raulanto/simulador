//! Lo que pasa dentro del líquido: macerado, fermentación, carbonatación y clarificación. Son
//! modelos de juguete, deterministas y con el orden de magnitud correcto; no son cinética real.

use crate::vessel::Vessel;

/// Densidad final y velocidad de la fermentación a 20 °C, por s.
pub const FINAL_DENSITY: f64 = 1010.0;
const FERMENT_RATE: f64 = 2e-5;
/// Conversión del macerado: rango de temperatura, densidad del mosto y velocidad, por s.
const MASH_RANGE_C: (f64, f64) = (62.0, 72.0);
/// Puntos de densidad por kg de malta en 1 L (309 L·kg⁻¹ ≈ 37 PPG) y eficiencia supuesta.
pub const MALT_POTENTIAL: f64 = 309.0;
pub const MASH_EFFICIENCY: f64 = 0.75;
const MASH_RATE: f64 = 1.5e-3;
/// pH al que tiende el mosto y conductividad que suma cada punto de densidad, µS/cm.
const WORT_PH: f64 = 5.4;
const CONDUCTIVITY_PER_POINT: f64 = 40.0;
const WORT_TURBIDITY: f64 = 40.0;
/// La fermentación baja el pH esto por kg/m³ de densidad consumida (unos 1,1 de pH en 40
/// puntos) y no lo deja bajar de `BEER_PH`.
const PH_PER_POINT: f64 = 0.0275;
const BEER_PH: f64 = 4.1;
/// La levadura consume el oxígeno: fracción por s a actividad 1.
const OXYGEN_UPTAKE: f64 = 2e-3;
/// Levadura en suspensión durante la fermentación y sedimentación en frío, NTU y por s.
const YEAST_TURBIDITY: f64 = 80.0;
const SETTLE_RATE: f64 = 5e-5;
const CLEAR_NTU: f64 = 2.0;
/// Cuánto se acerca el CO₂ disuelto a su equilibrio, por s: en fermentación y con regulador.
const CO2_FERMENT_RATE: f64 = 2e-4;
const CO2_PRESSURE_RATE: f64 = 1e-4;

/// Actividad de la levadura según la temperatura: nada bajo 8 °C.
fn activity(v: &Vessel) -> f64 {
    ((v.temp_c - 8.0) / 12.0).clamp(0.0, 1.5)
}

/// CO₂ disuelto de equilibrio, g/L, a la presión manométrica y temperatura del recipiente
/// (ley de Henry, ajuste de las tablas de carbonatación ASBC).
pub fn co2_equilibrium(pressure_pa: f64, temp_c: f64) -> f64 {
    let psi = pressure_pa.max(0.0) / 6_894.757 + 14.695_9;
    let t_f = temp_c * 9.0 / 5.0 + 32.0;
    let vol = psi * (0.018_21 + 0.090_115 * (-(t_f - 32.0) / 43.11).exp()) - 0.003_342;
    vol.max(0.0) * 1.977
}

/// Entre 62 y 72 °C la malta de la olla se convierte en azúcar: la densidad sube hacia la que
/// dan sus kg en el volumen de agua, el pH baja hacia el del mosto y sube la conductividad.
pub fn mash(v: &mut Vessel, dt: f64) {
    if v.grist_kg <= 0.0
        || v.volume_l <= 0.0
        || !(MASH_RANGE_C.0..=MASH_RANGE_C.1).contains(&v.temp_c)
    {
        return;
    }
    let step = (MASH_RATE * dt).min(1.0);
    let converted = v.grist_kg * step;
    v.grist_kg -= converted;
    let points = converted * MALT_POTENTIAL * MASH_EFFICIENCY / v.volume_l;
    v.density += points;
    v.conductivity += points * CONDUCTIVITY_PER_POINT;
    v.ph += (WORT_PH - v.ph) * step;
    v.turbidity += (WORT_TURBIDITY - v.turbidity) * step;
}

/// La levadura baja la densidad hacia la final (más rápido con calor), consume el oxígeno,
/// acidifica, enturbia y satura de CO₂.
pub fn ferment(v: &mut Vessel, dt: f64) {
    let a = activity(v);
    if v.density > FINAL_DENSITY && a > 0.0 {
        let drop = (v.density - FINAL_DENSITY) * (FERMENT_RATE * a * dt).min(1.0);
        v.density -= drop;
        v.ph = (v.ph - drop * PH_PER_POINT).max(BEER_PH);
        v.oxygen_mg_l -= v.oxygen_mg_l * (OXYGEN_UPTAKE * a * dt).min(1.0);
        v.turbidity += (YEAST_TURBIDITY - v.turbidity) * (FERMENT_RATE * 10.0 * a * dt).min(1.0);
        let eq = co2_equilibrium(v.pressure_pa, v.temp_c);
        v.co2_g_l += (eq - v.co2_g_l) * (CO2_FERMENT_RATE * a * dt).min(1.0);
    }
}

/// Con regulador de CO₂ el líquido se carbonata hacia el equilibrio; en frío la levadura
/// sedimenta.
pub fn condition(v: &mut Vessel, dt: f64) {
    if v.pressure_pa > 0.0 {
        let eq = co2_equilibrium(v.pressure_pa, v.temp_c);
        if eq > v.co2_g_l {
            v.co2_g_l += (eq - v.co2_g_l) * (CO2_PRESSURE_RATE * dt).min(1.0);
        }
    }
    if v.temp_c < 4.0 && activity(v) == 0.0 {
        v.turbidity += (CLEAR_NTU - v.turbidity) * (SETTLE_RATE * dt).min(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vessel::WATER_DENSITY;

    #[test]
    fn mash_needs_malt_and_converts_it_into_density() {
        let mut v = Vessel::empty(60.0);
        v.fill(20.0, 67.0, WATER_DENSITY);
        for _ in 0..600 {
            mash(&mut v, 1.0);
        }
        assert_eq!(v.density, WATER_DENSITY, "sin malta no hay mosto");
        v.grist_kg = 5.0;
        for _ in 0..20_000 {
            mash(&mut v, 1.0);
        }
        // 5 kg × 309 × 0,75 / 20 L ≈ 58 puntos sobre el agua.
        let target = WATER_DENSITY + 5.0 * MALT_POTENTIAL * MASH_EFFICIENCY / 20.0;
        assert!((v.density - target).abs() < 0.5, "{}", v.density);
        assert!(v.grist_kg < 1e-6);
        assert!((v.ph - WORT_PH).abs() < 0.05 && v.conductivity > 2000.0);
    }

    #[test]
    fn fermentation_drops_ph_and_oxygen_and_builds_co2() {
        let mut v = Vessel::empty(60.0);
        v.fill(40.0, 20.0, 1050.0);
        v.ph = WORT_PH;
        let o2 = v.oxygen_mg_l;
        assert!(o2 > 8.0, "el agua llega saturada de aire: {o2}");
        for _ in 0..3600 {
            ferment(&mut v, 1.0);
        }
        assert!(v.oxygen_mg_l < o2 * 0.01, "la levadura se come el oxígeno");
        for _ in 0..400_000 {
            ferment(&mut v, 1.0);
        }
        assert!(v.density < 1012.0 && v.ph < 4.5, "{} {}", v.density, v.ph);
        // A 1 atm y 20 °C la cerveza abierta queda con unos 1,7 g/L.
        assert!(
            (v.co2_g_l - co2_equilibrium(0.0, 20.0)).abs() < 0.1,
            "{}",
            v.co2_g_l
        );
    }

    #[test]
    fn regulator_carbonates_cold_beer() {
        let mut v = Vessel::empty(60.0);
        v.fill(40.0, 2.0, 1010.0);
        v.pressure_pa = 100_000.0;
        for _ in 0..100_000 {
            condition(&mut v, 1.0);
        }
        // 1 bar a 2 °C son unos 2,9 vol, ~5,8 g/L.
        assert!((v.co2_g_l - 5.8).abs() < 0.3, "{}", v.co2_g_l);
    }
}
