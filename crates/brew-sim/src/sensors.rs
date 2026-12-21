//! Lectura de sensores con la ficha de su tipo de instrumento:
//! - T90 como filtro de primer orden: τ = T90 / ln 10 = T90 / 2,303, así el 90 % de un escalón
//!   llega en T90.
//! - Ruido gaussiano (Box–Muller) de σ = el mayor entre el `noise` del sensor y exactitud/2
//!   (la exactitud es la cota con k = 2, ≈ 95 %), recortado en ±2σ: con instrumento, el error
//!   nunca pasa su exactitud.
//! - Resolución: la mayor entre la del tipo y la del sensor.
//! - Saturación en LRV y URV, el rango calibrado del sensor (NAMUR NE 43 lo lleva a 3,8 y
//!   20,5 mA; la corriente la calcula `brew_core::sensor::diagnostic`).
//! - Deriva por uso (`SensorSim::drift_per_h`), que vuelve a cero al calibrar.
//! - Fallas simuladas: deriva, valor congelado, ruido excesivo, picos, sobrerango y bajo
//!   rango; sin comunicación no hay lectura nueva y con batería baja se pierde una de cada
//!   cuatro. El lazo abierto y el cortocircuito no cambian el valor: el dominio lo descarta
//!   por la corriente.
//! - Valor forzado (`SensorSim::forced`): sale tal cual, sin filtro ni ruido.
//!
//! Sin tipo de instrumento se usan la resolución y el ruido del sensor, sin filtro.

use brew_core::catalog::InstrumentType;
use brew_core::{Sensor, SensorFault};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::RngCore;

/// La deriva crece esta fracción del rango por segundo (3,6 % en una hora).
const DRIFT_PER_S: f64 = 1e-5;
const EXCESS_NOISE: f64 = 10.0;

/// Número uniforme en (0, 1] a partir del generador sembrado.
fn uniform(rng: &mut ChaCha8Rng) -> f64 {
    ((rng.next_u64() >> 11) + 1) as f64 / (1u64 << 53) as f64
}

/// Normal estándar (Box–Muller), recortada en ±2.
fn gaussian(rng: &mut ChaCha8Rng) -> f64 {
    let (u1, u2) = (uniform(rng), uniform(rng));
    ((-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()).clamp(-2.0, 2.0)
}

/// Lo que el motor recuerda de cada sensor entre pasos.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Probe {
    /// Valor que ve el elemento sensor después del filtro T90.
    pub filtered: Option<f64>,
    /// Última lectura, para la falla de valor congelado.
    pub last: Option<f64>,
    /// Deriva acumulada por la falla «Deriva», en la unidad del sensor.
    pub drift: f64,
    /// Deriva por uso desde la última calibración.
    pub wear: f64,
    /// Marca de la calibración que vio, en ms Unix: si cambia, el uso vuelve a cero.
    pub calibrated_ms: Option<i64>,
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

/// Una lectura del sensor a partir del valor que vio el elemento (`seen`, ya filtrado). `dt`
/// es el tiempo desde la lectura anterior. `None`: no hay lectura nueva (sin comunicación o
/// batería baja) y vale la anterior.
pub fn measure(
    sensor: &Sensor,
    instrument: Option<&InstrumentType>,
    seen: f64,
    probe: &mut Probe,
    dt: f64,
    rng: &mut ChaCha8Rng,
) -> Option<f64> {
    let span = sensor.range.max - sensor.range.min;
    let (mut sigma, resolution) = match instrument {
        Some(i) => (
            sensor.noise.max(i.accuracy_abs() / 2.0),
            sensor.resolution.max(i.resolution),
        ),
        None => (sensor.noise, sensor.resolution),
    };
    let calibrated = sensor.calibration.as_ref().map(|c| c.at.as_millisecond());
    if calibrated != probe.calibrated_ms {
        probe.calibrated_ms = calibrated;
        probe.wear = 0.0;
    }
    probe.wear += sensor.sim.drift_per_h * dt / 3600.0;
    let mut spike = 0.0;
    match sensor.fault {
        Some(SensorFault::CommLoss) => return None,
        Some(SensorFault::LowBattery) if uniform(rng) <= 0.25 => return None,
        Some(SensorFault::Frozen) => {
            if let Some(last) = probe.last {
                return Some(last);
            }
        }
        Some(SensorFault::Spikes) if uniform(rng) <= sensor.sim.spike_chance => {
            let sign = if uniform(rng) <= 0.5 { -1.0 } else { 1.0 };
            spike = sign * sensor.sim.spike_size * span;
        }
        Some(SensorFault::Drift) => probe.drift += span * DRIFT_PER_S * dt,
        Some(SensorFault::ExcessNoise) => sigma *= EXCESS_NOISE,
        Some(SensorFault::OverRange) => return Some(remember(probe, sensor.range.max)),
        Some(SensorFault::UnderRange) => return Some(remember(probe, sensor.range.min)),
        _ => {}
    }
    if let Some(v) = sensor.sim.forced {
        return Some(remember(probe, v));
    }
    if sensor.fault != Some(SensorFault::Drift) {
        probe.drift = 0.0;
    }
    let raw = sensor.calibrate(seen) + probe.drift + probe.wear + spike + sigma * gaussian(rng);
    let stepped = if resolution > 0.0 {
        (raw / resolution).round() * resolution
    } else {
        raw
    };
    // + 0.0: un redondeo de -0,2 da -0,0, que no debe mostrarse con signo.
    Some(remember(
        probe,
        stepped.clamp(sensor.range.min, sensor.range.max) + 0.0,
    ))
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
            sim: Default::default(),
        }
    }

    fn read(s: &Sensor, i: Option<&InstrumentType>, seed: u64, truth: f64) -> Vec<f64> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut probe = Probe::default();
        (0..20)
            .filter_map(|_| measure(s, i, truth, &mut probe, 1.0, &mut rng))
            .collect()
    }

    #[test]
    fn same_seed_same_readings_within_noise_and_resolution() {
        let s = sensor();
        let a = read(&s, None, 7, 50.0);
        assert_eq!(a, read(&s, None, 7, 50.0));
        assert_ne!(a, read(&s, None, 8, 50.0));
        for v in a {
            // 50 × 1,01 − 0,5 = 50, ± 2σ = 0,4 de ruido y ± 0,05 de resolución.
            assert!((v - 50.0).abs() <= 0.45 + 1e-9, "{v}");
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
        s.fault = Some(SensorFault::CommLoss);
        assert_eq!(measure(&s, None, 90.0, &mut probe, 1.0, &mut rng), None);
        s.fault = Some(SensorFault::Drift);
        for _ in 0..3600 {
            measure(&s, None, 50.0, &mut probe, 1.0, &mut rng);
        }
        let drifted = measure(&s, None, 50.0, &mut probe, 1.0, &mut rng).unwrap_or_default();
        assert!(drifted > 53.5, "deriva de ~4,3 en una hora: {drifted}");
    }

    #[test]
    fn wear_drifts_until_calibrated_spikes_and_forced_value() {
        let mut s = sensor();
        s.noise = 0.0;
        s.sim.drift_per_h = 2.0;
        let mut rng = ChaCha8Rng::seed_from_u64(4);
        let mut probe = Probe::default();
        let mut v = 0.0;
        for _ in 0..3600 {
            v = measure(&s, None, 50.0, &mut probe, 1.0, &mut rng).unwrap_or_default();
        }
        assert!((v - 52.0).abs() < 0.11, "2 por hora de uso: {v}");
        s.calibration = Some(brew_core::sensor::Calibration {
            at: jiff::Timestamp::UNIX_EPOCH,
            by: None,
            from: (1.0, 0.0),
            to: (1.01, -0.5),
        });
        let v = measure(&s, None, 50.0, &mut probe, 1.0, &mut rng).unwrap_or_default();
        assert!((v - 50.0).abs() < 0.11, "calibrar quita el uso: {v}");
        s.sim.drift_per_h = 0.0;
        s.sim.spike_chance = 1.0;
        s.fault = Some(SensorFault::Spikes);
        let v = measure(&s, None, 50.0, &mut probe, 1.0, &mut rng).unwrap_or_default();
        assert!((v - 50.0).abs() >= 29.9, "pico de un cuarto del rango: {v}");
        s.fault = None;
        s.sim.forced = Some(78.0);
        assert_eq!(
            measure(&s, None, 50.0, &mut probe, 1.0, &mut rng),
            Some(78.0)
        );
    }
}
