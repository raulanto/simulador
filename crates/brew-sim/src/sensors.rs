//! Lectura de sensores: valor verdadero con ganancia, offset, ruido sembrado, resolución y rango.

use brew_core::Sensor;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::RngCore;

/// Número uniforme en [-1, 1) a partir del generador sembrado.
fn unit_noise(rng: &mut ChaCha8Rng) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

pub fn measure(sensor: &Sensor, truth: f64, rng: &mut ChaCha8Rng) -> f64 {
    let raw = sensor.calibrate(truth) + sensor.noise * unit_noise(rng);
    let stepped = if sensor.resolution > 0.0 {
        (raw / sensor.resolution).round() * sensor.resolution
    } else {
        raw
    };
    // + 0.0: un redondeo de -0,2 da -0,0, que no debe mostrarse con signo.
    stepped.clamp(sensor.range.min, sensor.range.max) + 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use brew_core::{ElementId, Range, SensorKind, Unit};
    use rand_chacha::rand_core::SeedableRng;

    fn sensor() -> Sensor {
        Sensor {
            id: ElementId::new("tt-1"),
            tag: "TT-1".into(),
            kind: SensorKind::Temperature,
            unit: Unit::Celsius,
            equipment_id: ElementId::new("tk-1"),
            instrument: None,
            range: Range {
                min: 0.0,
                max: 120.0,
            },
            resolution: 0.1,
            offset: -0.5,
            gain: 1.01,
            period_s: 1.0,
            noise: 0.2,
            thresholds: vec![],
        }
    }

    #[test]
    fn same_seed_same_readings_within_noise_and_resolution() {
        let s = sensor();
        let read = |seed| {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            (0..20)
                .map(|_| measure(&s, 50.0, &mut rng))
                .collect::<Vec<_>>()
        };
        let a = read(7);
        assert_eq!(a, read(7));
        assert_ne!(a, read(8));
        for v in a {
            // 50 × 1,01 − 0,5 = 50, ± 0,2 de ruido y ± 0,05 de resolución.
            assert!((v - 50.0).abs() <= 0.25 + 1e-9, "{v}");
            assert!(((v * 10.0).round() - v * 10.0).abs() < 1e-6);
        }
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        assert_eq!(measure(&s, 500.0, &mut rng), 120.0, "satura en el rango");
    }
}
