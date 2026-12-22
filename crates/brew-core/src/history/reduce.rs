//! Reducción de datos: una lectura se guarda si se movió más que la banda muerta desde la
//! última guardada, si pasó el latido o si cambió su calidad. La primera siempre se guarda.

use std::collections::HashMap;

use crate::sensor::Sensor;

/// Banda muerta de un sensor: `pct` % de su rango, y nunca menos que su resolución.
pub fn band_for(sensor: &Sensor, pct: f64) -> f64 {
    let span = (sensor.range.max - sensor.range.min).abs();
    (span * pct / 100.0).max(sensor.resolution.max(0.0))
}

#[derive(Debug, Clone, Default)]
pub struct Reducer {
    heartbeat_s: f64,
    /// Por tag: última guardada (t, valor, calidad).
    last: HashMap<String, (f64, f64, &'static str)>,
}

impl Reducer {
    pub fn new(heartbeat_s: f64) -> Self {
        Self {
            heartbeat_s,
            last: HashMap::new(),
        }
    }

    /// ¿Se guarda esta lectura? Si sí, pasa a ser la última.
    pub fn keep(
        &mut self,
        tag: &str,
        t_s: f64,
        value: f64,
        band: f64,
        quality: &'static str,
    ) -> bool {
        let keep = match self.last.get(tag) {
            None => true,
            Some(&(t0, v0, q0)) => {
                q0 != quality
                    || (value - v0).abs() > band
                    || t_s - t0 >= self.heartbeat_s
                    || value.is_finite() != v0.is_finite()
            }
        };
        if keep {
            self.last.insert(tag.to_string(), (t_s, value, quality));
        }
        keep
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_first_big_moves_quality_changes_and_the_heartbeat() {
        let mut r = Reducer::new(10.0);
        assert!(r.keep("TT", 0.0, 20.0, 0.5, "OK"));
        assert!(!r.keep("TT", 1.0, 20.3, 0.5, "OK"), "dentro de la banda");
        assert!(r.keep("TT", 2.0, 20.6, 0.5, "OK"));
        assert!(r.keep("TT", 3.0, 20.6, 0.5, "F"), "cambió la calidad");
        assert!(!r.keep("TT", 12.0, 20.6, 0.5, "F"));
        assert!(r.keep("TT", 13.0, 20.6, 0.5, "F"), "latido");
        assert!(r.keep("PT", 13.0, 1.0, 0.5, "OK"), "otro tag");
    }
}
