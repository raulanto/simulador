//! Validación de las alarmas de un sensor (ISA-18.2), con el problema de cada campo para
//! mostrarlo bajo el campo: valor dentro de LRV–URV, orden LL < L < H < HH, un solo límite de
//! cada clase, banda muerta menor que la separación entre límites vecinos, retardos con
//! sentido y motivo cuando no está en servicio.

use super::{Alarm, AlarmMode, Limit, Sensor};

/// Problema de una alarma: su posición en la lista, el campo y el texto.
#[derive(Debug, Clone, PartialEq)]
pub struct AlarmProblem {
    pub index: usize,
    pub field: &'static str,
    pub text: String,
}

/// Rango del orden de los límites, de abajo hacia arriba.
fn rank(l: Limit) -> u8 {
    match l {
        Limit::LowLow => 0,
        Limit::Low => 1,
        Limit::High => 2,
        Limit::HighHigh => 3,
    }
}

pub fn problems(sensor: &Sensor, alarms: &[Alarm]) -> Vec<AlarmProblem> {
    let mut out = Vec::new();
    let mut put = |index, field, text: String| out.push(AlarmProblem { index, field, text });
    let r = sensor.range;
    for (i, a) in alarms.iter().enumerate() {
        if !a.value.is_finite() || a.value < r.min || a.value > r.max {
            put(
                i,
                "valor",
                format!(
                    "debe estar entre {} y {} {}",
                    r.min,
                    r.max,
                    sensor.unit.symbol()
                ),
            );
        }
        if !(a.deadband.is_finite() && a.deadband >= 0.0) {
            put(i, "banda", "va de 0 en adelante".into());
        }
        for (field, d) in [
            ("activación", a.on_delay_s),
            ("desactivación", a.off_delay_s),
        ] {
            if !(d.is_finite() && (0.0..=3600.0).contains(&d)) {
                put(i, field, "entre 0 y 3600 s".into());
            }
        }
        if a.mode != AlarmMode::InService && a.mode_reason.trim().is_empty() {
            put(
                i,
                "motivo",
                format!("di por qué está «{}»", a.mode.label().to_lowercase()),
            );
        }
        if alarms[..i].iter().any(|b| b.limit == a.limit) {
            put(i, "límite", format!("ya hay una alarma {}", a.limit.code()));
        }
        for b in alarms.iter().filter(|b| rank(b.limit) < rank(a.limit)) {
            if b.value >= a.value {
                put(
                    i,
                    "valor",
                    format!(
                        "{} debe quedar por encima de {} ({})",
                        a.limit.code(),
                        b.limit.code(),
                        b.value
                    ),
                );
            } else if a.deadband >= a.value - b.value || b.deadband >= a.value - b.value {
                put(
                    i,
                    "banda",
                    format!(
                        "debe ser menor que la separación con {} ({:.3})",
                        b.limit.code(),
                        a.value - b.value
                    ),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor::Priority;
    use crate::test_support::project;

    fn alarm(limit: Limit, value: f64, deadband: f64) -> Alarm {
        Alarm {
            limit,
            value,
            deadband,
            priority: Priority::Medium,
            ..Default::default()
        }
    }

    #[test]
    fn order_range_deadband_and_reason_are_checked_per_field() {
        let p = project();
        let s = &p.sensors[0];
        let ok = [
            alarm(Limit::Low, 10.0, 1.0),
            alarm(Limit::High, 80.0, 1.0),
            alarm(Limit::HighHigh, 95.0, 1.0),
        ];
        assert!(problems(s, &ok).is_empty());
        let fields = |a: &[Alarm]| {
            problems(s, a)
                .into_iter()
                .map(|p| (p.index, p.field))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            fields(&[
                alarm(Limit::High, 80.0, 0.0),
                alarm(Limit::HighHigh, 70.0, 0.0)
            ]),
            [(1, "valor")]
        );
        assert_eq!(
            fields(&[
                alarm(Limit::High, 80.0, 0.0),
                alarm(Limit::HighHigh, 82.0, 3.0)
            ]),
            [(1, "banda")]
        );
        assert_eq!(fields(&[alarm(Limit::High, 500.0, 0.0)]), [(0, "valor")]);
        assert_eq!(
            fields(&[alarm(Limit::High, 80.0, 0.0), alarm(Limit::High, 90.0, 0.0)]),
            [(1, "límite")]
        );
        let mut off = alarm(Limit::Low, 10.0, 0.0);
        off.mode = AlarmMode::OutOfService;
        assert_eq!(fields(&[off]), [(0, "motivo")]);
    }
}
