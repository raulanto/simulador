//! Cálculo de cargas por circuito: potencia de los equipos, corriente, capacidad del cable
//! (IEC 60364-5-52, cobre y PVC, método C, 30 °C) y caída de tensión.

use super::Circuit;
use crate::equipment::EquipmentKind;
use crate::project::Project;

/// Resistividad del cobre a 70 °C, Ω·mm²/m.
const RHO_CU: f64 = 0.0225;

/// Capacidad del cable de cobre con PVC, método C (IEC 60364-5-52, tabla B.52.4), A.
pub fn ampacity_a(section_mm2: f64, phases: u8) -> f64 {
    const TABLE: [(f64, f64, f64); 9] = [
        // (mm², 2 conductores cargados, 3 conductores cargados)
        (1.5, 19.5, 17.5),
        (2.5, 27.0, 24.0),
        (4.0, 36.0, 32.0),
        (6.0, 46.0, 41.0),
        (10.0, 63.0, 57.0),
        (16.0, 85.0, 76.0),
        (25.0, 112.0, 96.0),
        (35.0, 138.0, 119.0),
        (50.0, 168.0, 144.0),
    ];
    TABLE
        .iter()
        .rev()
        .find(|(s, ..)| section_mm2 >= *s)
        .map_or(
            0.0,
            |(_, two, three)| if phases == 3 { *three } else { *two },
        )
}

/// Lo que pide un circuito con todas sus cargas encendidas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircuitLoad {
    pub power_w: f64,
    pub current_a: f64,
    /// Lo que aguanta el cable, A.
    pub ampacity_a: f64,
    /// Caída de tensión en el cable, % de la tensión del circuito.
    pub drop_pct: f64,
    /// Corriente sobre la nominal de la protección, %.
    pub use_pct: f64,
}

/// Factor de potencia típico: 1 para resistencias, 0,85 para motores.
fn power_factor(kind: EquipmentKind) -> f64 {
    match kind {
        EquipmentKind::Heater => 1.0,
        _ => 0.85,
    }
}

/// La carga del circuito; \`only_on\`: solo los equipos encendidos (para el disparo en marcha).
pub fn load(p: &Project, c: &Circuit, only_on: bool) -> CircuitLoad {
    let mut power_w = 0.0;
    let mut current_a = 0.0;
    for e in c.loads.iter().filter_map(|id| p.equipment(id)) {
        if only_on && e.state != crate::equipment::EquipmentState::On {
            continue;
        }
        let w = e.power_w.unwrap_or(0.0).max(0.0);
        let pf = power_factor(e.kind);
        power_w += w;
        current_a += if c.phases == 3 {
            w / (3f64.sqrt() * c.voltage_v * pf)
        } else {
            w / (c.voltage_v * pf)
        };
    }
    // Ida y vuelta en monofásica; √3 en trifásica.
    let k = if c.phases == 3 { 3f64.sqrt() } else { 2.0 };
    let drop_v = k * RHO_CU * c.cable.length_m * current_a / c.cable.section_mm2.max(f64::EPSILON);
    CircuitLoad {
        power_w,
        current_a,
        ampacity_a: ampacity_a(c.cable.section_mm2, c.phases),
        drop_pct: 100.0 * drop_v / c.voltage_v.max(f64::EPSILON),
        use_pct: 100.0 * current_a / c.protection.rating_a.max(f64::EPSILON),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::anchor::tests::with_loose_heater;

    #[test]
    fn a_5_5_kw_heater_at_240_v_draws_about_23_a() {
        let mut p = with_loose_heater();
        if let Some(e) = p.equipment.iter_mut().find(|e| e.id.0 == "eh-1") {
            e.power_w = Some(5500.0);
        }
        let el = super::super::tests::sample(&["eh-1"], 25.0);
        let l = load(&p, &el.circuits[0], false);
        assert!((l.current_a - 22.9).abs() < 0.1, "{}", l.current_a);
        assert_eq!(l.ampacity_a, 27.0);
        assert!(l.use_pct > 90.0 && l.use_pct < 92.0);
        assert!(l.drop_pct > 0.0 && l.drop_pct < 3.0);
        assert_eq!(
            load(&p, &el.circuits[0], true).current_a,
            0.0,
            "apagada no pide"
        );
    }
}
