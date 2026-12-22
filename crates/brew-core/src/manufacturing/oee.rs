//! OEE = disponibilidad × rendimiento × calidad, con las seis grandes pérdidas.
//!
//! - Tiempo planeado: todo menos fuera de turno y mantenimiento preventivo.
//! - Disponibilidad: se pierde por fallas, cambios de formato y falta de operador.
//! - Rendimiento: con tiempo de ciclo ideal, piezas × ciclo ideal / tiempo disponible; sin él,
//!   el tiempo encendido sobre el disponible (los paros menores y la espera son la pérdida).
//! - Calidad: buenas / hechas; 1 si no hay conteo.

use super::Machine;

pub const LOSSES: [&str; 6] = [
    "Averías",
    "Cambios y ajustes",
    "Paros menores y espera",
    "Velocidad reducida",
    "Defectos",
    "Rechazo al arrancar",
];

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Oee {
    pub planned_h: f64,
    pub available_h: f64,
    pub availability: f64,
    pub performance: f64,
    pub quality: f64,
    /// Horas perdidas en el orden de `LOSSES`.
    pub losses_h: [f64; 6],
    pub total: u64,
    pub good: u64,
}

impl Oee {
    pub fn oee(&self) -> f64 {
        self.availability * self.performance * self.quality
    }

    pub fn of(m: &Machine, ideal_cycle_s: Option<f64>) -> Self {
        let t = &m.times;
        let planned = t.total() - t.off_shift - t.maintenance;
        let lost_a = t.failure + t.setup + t.no_operator;
        let available = (planned - lost_a).max(0.0);
        let ratio = |a: f64, b: f64| {
            if b > 0.0 {
                (a / b).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let availability = if planned > 0.0 {
            ratio(available, planned)
        } else {
            0.0
        };
        let made = m.total as f64;
        let (performance, speed_loss) = match ideal_cycle_s {
            Some(c) if m.total > 0 => {
                let ideal = made * c;
                (ratio(ideal, available), (t.running - ideal).max(0.0))
            }
            _ => (ratio(t.running, available), 0.0),
        };
        let quality = if m.total > 0 {
            m.good as f64 / made
        } else {
            1.0
        };
        let per = ideal_cycle_s.unwrap_or(if m.total > 0 { t.running / made } else { 0.0 });
        let bad = m
            .total
            .saturating_sub(m.good)
            .saturating_sub(m.startup_rejects) as f64;
        let h = |s: f64| s / 3600.0;
        Self {
            planned_h: h(planned),
            available_h: h(available),
            availability,
            performance,
            quality,
            losses_h: [
                h(t.failure),
                h(t.setup + t.no_operator),
                h(t.starved + t.blocked + t.idle),
                h(speed_loss),
                h(bad * per),
                h(m.startup_rejects as f64 * per),
            ],
            total: m.total,
            good: m.good,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manufacturing::Times;

    #[test]
    fn known_numbers() {
        // 8 h de turno, 1 h de falla, 7 h disponibles; 6 h encendido; ciclo ideal 60 s,
        // 300 piezas (5 h ideales), 285 buenas.
        let m = Machine {
            times: Times {
                failure: 3600.0,
                running: 6.0 * 3600.0,
                idle: 3600.0,
                off_shift: 16.0 * 3600.0,
                ..Times::default()
            },
            total: 300,
            good: 285,
            ..Machine::default()
        };
        let o = Oee::of(&m, Some(60.0));
        assert!((o.planned_h - 8.0).abs() < 1e-9);
        assert!((o.availability - 7.0 / 8.0).abs() < 1e-9);
        assert!((o.performance - 5.0 / 7.0).abs() < 1e-9);
        assert!((o.quality - 0.95).abs() < 1e-9);
        assert!((o.oee() - 0.875 * 5.0 / 7.0 * 0.95).abs() < 1e-9);
        assert!((o.losses_h[0] - 1.0).abs() < 1e-9);
        assert!(
            (o.losses_h[3] - 1.0).abs() < 1e-9,
            "6 h encendido, 5 h ideales"
        );
        assert!((o.losses_h[4] - 0.25).abs() < 1e-9, "15 malas de 60 s");
    }
}
