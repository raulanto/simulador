//! Lectura de sensores con la ficha de su tipo de instrumento:
//! - T90 como filtro de primer orden: τ = T90 / ln 10 = T90 / 2,303, así el 90 % de un escalón
//!   llega en T90.
//! - Exactitud como cota del error con k = 2 (≈ 95 %): ruido uniforme de semiancho
//!   exactitud·√3/2, que da σ = exactitud/2 y nunca la pasa. Si el sensor pide más ruido
//!   (`noise`), se usa el suyo.
//! - Resolución: la mayor entre la del tipo y la del sensor.
//! - Saturación en LRV y URV, el rango calibrado del sensor (NAMUR NE 43 lo lleva a 3,8 y
//!   20,5 mA; la corriente la calcula `brew_core::sensor::diagnostic`).
//! - Fallas simuladas: deriva, valor congelado, ruido excesivo, sobrerango y bajo rango. El
//!   lazo abierto y el cortocircuito no cambian el valor: el dominio lo descarta por la
//!   corriente.
//!
//! Sin tipo de instrumento se usan la resolución y el ruido del sensor, sin filtro.

use brew_core::catalog::InstrumentType;
use brew_core::{Sensor, SensorFault};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::RngCore;

/// La deriva crece esta fracción del rango por segundo (3,6 % en una hora).
const DRIFT_PER_S: f64 = 1e-5;
const EXCESS_NOISE: f64 = 10.0;

/// Número uniforme en [-1, 1) a partir del generador sembrado.
fn unit_noise(rng: &mut ChaCha8Rng) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// Lo que el motor recuerda de cada sensor entre pasos.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Probe {
    /// Valor que ve el elemento sensor después del filtro T90.
    pub filtered: Option<f64>,
    /// Última lectura, para la falla de valor congelado.
    pub last: Option<f64>,
    /// Deriva acumulada, en la unidad del sensor.
    pub drift: f64,
}

impl Probe {
    /// Avanza el filtro T90 un paso `dt` hacia `truth`.
    pub fn follow(&mut self, truth: f64, t90_s: f64, dt: f64) -> f64 {
        let next = match self.filtered {
            Some(f) if t90_s > 0.0 => {
                let tau = t90_s / std::f64::consts::LN_10;
                f + (truth - f) * (1.0 - (-dt / tau).exp())
            }
            _ => truth,
        };
        self.filtered = Some(next);
        next
    }
}

/// Una lectura del sensor a partir del valor que vio el elemento (`seen`, ya filtrado).
pub fn measure(
    sensor: &Sensor,
    instrument: Option<&InstrumentType>,
    seen: f64,
    probe: &mut Probe,
    dt: f64,
    rng: &mut ChaCha8Rng,
) -> f64 {
    let span = sensor.range.max - sensor.range.min;
    let (mut amplitude, resolution) = match instrument {
        Some(i) => (
            sensor.noise.max(i.accuracy_abs() * 3f64.sqrt() / 2.0),
            sensor.resolution.max(i.resolution),
        ),
        None => (sensor.noise, sensor.resolution),
    };
    match sensor.fault {
        Some(SensorFault::Frozen) => {
            if let Some(last) = probe.last {
                return last;
            }
        }
        Some(SensorFault::Drift) => probe.drift += span * DRIFT_PER_S * dt,
        Some(SensorFault::ExcessNoise) => amplitude *= EXCESS_NOISE,
        Some(SensorFault::OverRange) => return remember(probe, sensor.range.max),
        Some(SensorFault::UnderRange) => return remember(probe, sensor.range.min),
        _ => {}
    }
    if sensor.fault != Some(SensorFault::Drift) {
        probe.drift = 0.0;
    }
    let raw = sensor.calibrate(seen) + probe.drift + amplitude * unit_noise(rng);
    let stepped = if resolution > 0.0 {
        (raw / resolution).round() * resolution
    } else {
        raw
    };
    // + 0.0: un redondeo de -0,2 da -0,0, que no debe mostrarse con signo.
    remember(
        probe,
        stepped.clamp(sensor.range.min, sensor.range.max) + 0.0,
    )
}

fn remember(probe: &mut Probe, v: f64) -> f64 {
    probe.last = Some(v);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use brew_core::catalog::base_instruments;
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
            alarms: vec![],
            display: None,
            fault: None,
            location: Default::default(),
            pipe: None,
            calibration: None,
        }
    }

    fn read(s: &Sensor, i: Option<&InstrumentType>, seed: u64, truth: f64) -> Vec<f64> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut probe = Probe::default();
        (0..20)
            .map(|_| measure(s, i, truth, &mut probe, 1.0, &mut rng))
            .collect()
    }

    #[test]
    fn same_seed_same_readings_within_noise_and_resolution() {
        let s = sensor();
        let a = read(&s, None, 7, 50.0);
        assert_eq!(a, read(&s, None, 7, 50.0));
        assert_ne!(a, read(&s, None, 8, 50.0));
        for v in a {
            // 50 × 1,01 − 0,5 = 50, ± 0,2 de ruido y ± 0,05 de resolución.
            assert!((v - 50.0).abs() <= 0.25 + 1e-9, "{v}");
            assert!(((v * 10.0).round() - v * 10.0).abs() < 1e-6);
        }
        assert_eq!(read(&s, None, 1, 500.0)[0], 120.0, "satura en el URV");
    }

    #[test]
    fn instrument_accuracy_bounds_the_error() {
        let mut s = sensor();
        s.noise = 0.0;
        s.offset = 0.0;
        s.gain = 1.0;
        let all = base_instruments();
        let tc = all.iter().find(|i| i.id.0 == "inst-tc-k");
        let acc = tc.map_or(0.0, |i| i.accuracy_abs());
        let r = read(&s, tc, 3, 60.0);
        assert!(r.iter().all(|v| (v - 60.0).abs() <= acc + 0.05), "{r:?}");
        assert!(
            r.iter().any(|v| (v - 60.0).abs() > 0.2),
            "el termopar hace ruido"
        );
    }

    #[test]
    fn t90_filter_reaches_ninety_percent_in_t90() {
        let mut p = Probe::default();
        p.follow(0.0, 8.0, 1.0);
        let mut v = 0.0;
        for _ in 0..80 {
            v = p.follow(100.0, 8.0, 0.1);
        }
        assert!((v - 90.0).abs() < 0.5, "{v}");
    }

    #[test]
    fn faults_shape_the_reading() {
        let mut s = sensor();
        s.fault = Some(SensorFault::OverRange);
        assert_eq!(read(&s, None, 1, 50.0)[0], 120.0);
        s.fault = Some(SensorFault::Frozen);
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut probe = Probe::default();
        s.fault = None;
        let first = measure(&s, None, 50.0, &mut probe, 1.0, &mut rng);
        s.fault = Some(SensorFault::Frozen);
        assert_eq!(measure(&s, None, 90.0, &mut probe, 1.0, &mut rng), first);
        s.fault = Some(SensorFault::Drift);
        for _ in 0..3600 {
            measure(&s, None, 50.0, &mut probe, 1.0, &mut rng);
        }
        let drifted = measure(&s, None, 50.0, &mut probe, 1.0, &mut rng);
        assert!(drifted > 53.5, "deriva de ~4,3 en una hora: {drifted}");
    }
}
