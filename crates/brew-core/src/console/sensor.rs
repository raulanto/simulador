//! «sensor TAG …»: control en vivo de la simulación de un sensor (modo prueba). Los valores van
//! en la unidad del SI del sensor. Todo sale como `EditCommand::SetSensor` (se puede deshacer y
//! queda en la bitácora) o `Command::SetSensorFault`; el dominio rechaza en modo real.

use super::{ConsoleError, Request};
use crate::sensor::{Profile, Sensor, SensorFault};
use crate::{Command, EditCommand, Project};

fn number(w: Option<&&str>, what: &'static str) -> Result<f64, ConsoleError> {
    let w = w.ok_or(ConsoleError::Missing(what))?;
    w.replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| ConsoleError::Invalid((*w).into()))
}

fn fault(word: &str) -> Option<SensorFault> {
    let w = word.to_lowercase();
    SensorFault::ALL.into_iter().find(|f| {
        let label = f.label().to_lowercase();
        let stem = |s: &str| s.trim_end_matches(['a', 'o']).to_string();
        label == w || label.split_whitespace().any(|part| stem(part) == stem(&w))
    })
}

/// Un perfil escrito como en la consola («seno 60 5 600»); vacío o «quitar»: sin perfil.
pub fn parse_profile(text: &str) -> Result<Option<Profile>, ConsoleError> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Ok(None);
    }
    profile(&words)
}

/// El perfil en el mismo texto que acepta `parse_profile`.
pub fn profile_text(p: Option<Profile>) -> String {
    match p {
        None => String::new(),
        Some(Profile::Constant { value }) => format!("constante {value}"),
        Some(Profile::Ramp { from, rate_per_s }) => format!("rampa {from} {rate_per_s}"),
        Some(Profile::Sine {
            mean,
            amplitude,
            period_s,
        }) => format!("seno {mean} {amplitude} {period_s}"),
        Some(Profile::Step {
            before,
            after,
            at_s,
        }) => format!("escalon {before} {after} {at_s}"),
        Some(Profile::Daily { mean, amplitude }) => format!("diario {mean} {amplitude}"),
    }
}

fn profile(rest: &[&str]) -> Result<Option<Profile>, ConsoleError> {
    let n = |i: usize, what| number(rest.get(i), what);
    Ok(Some(match rest.first().copied() {
        Some("quitar") => return Ok(None),
        Some("constante") => Profile::Constant {
            value: n(1, "el valor")?,
        },
        Some("rampa") => Profile::Ramp {
            from: n(1, "el valor inicial")?,
            rate_per_s: n(2, "la pendiente por segundo")?,
        },
        Some("seno") => Profile::Sine {
            mean: n(1, "la media")?,
            amplitude: n(2, "la amplitud")?,
            period_s: n(3, "el periodo en s")?,
        },
        Some("escalon" | "escalón") => Profile::Step {
            before: n(1, "el valor antes")?,
            after: n(2, "el valor después")?,
            at_s: n(3, "el segundo del escalón")?,
        },
        Some("diario") => Profile::Daily {
            mean: n(1, "la media")?,
            amplitude: n(2, "la amplitud")?,
        },
        Some(other) => return Err(ConsoleError::Invalid(other.into())),
        None => {
            return Err(ConsoleError::Missing(
                "constante, rampa, seno, escalon, diario o quitar",
            ));
        }
    }))
}

pub(super) fn parse(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    let tag = rest.first().ok_or(ConsoleError::Missing("el sensor"))?;
    let s: &Sensor = project
        .sensors
        .iter()
        .find(|s| s.tag.eq_ignore_ascii_case(tag))
        .ok_or_else(|| ConsoleError::UnknownTag((*tag).into()))?;
    let args = &rest[1..];
    let mut next = s.clone();
    let sim = &mut next.sim;
    match args.first().copied() {
        None => return Ok(Request::Read(s.id.clone())),
        Some("falla") => {
            let fault = match args.get(1).copied() {
                Some("quitar") => None,
                Some(w) => Some(fault(w).ok_or_else(|| ConsoleError::Invalid(w.into()))?),
                None => return Err(ConsoleError::Missing("la falla o «quitar»")),
            };
            return Ok(Request::Run(Command::SetSensorFault {
                sensor_id: s.id.clone(),
                fault,
            }));
        }
        Some("forzar") => sim.forced = Some(number(args.get(1), "el valor")?),
        Some("soltar") => sim.forced = None,
        Some("ruido") => next.noise = number(args.get(1), "la σ del ruido")?,
        Some("deriva") => sim.drift_per_h = number(args.get(1), "la deriva por hora")?,
        Some("latencia") => {
            sim.latency_ms = number(args.get(1), "la latencia en ms")?;
            if args.get(2).is_some() {
                sim.jitter_ms = number(args.get(2), "el jitter en ms")?;
            }
        }
        Some("perdida" | "pérdida") => sim.loss = number(args.get(1), "la fracción perdida")?,
        Some("periodo") => next.period_s = number(args.get(1), "el periodo en s")?,
        Some("picos") => {
            sim.spike_chance = number(args.get(1), "la probabilidad")?;
            sim.spike_size = number(args.get(2), "el tamaño (fracción del rango)")?;
        }
        Some("perfil") => sim.profile = profile(&args[1..])?,
        Some("normal") => *sim = Default::default(),
        Some(other) => return Err(ConsoleError::Invalid(other.into())),
    }
    Ok(Request::Run(Command::Edit(EditCommand::SetSensor {
        sensor: Box::new(next),
    })))
}

#[cfg(test)]
mod tests {
    use super::super::parse;
    use super::*;
    use crate::test_support::project;

    fn set(line: &str) -> Sensor {
        match parse(line, &project()) {
            Ok(Request::Run(Command::Edit(EditCommand::SetSensor { sensor }))) => *sensor,
            other => panic!("{line}: {other:?}"),
        }
    }

    #[test]
    fn live_control_of_a_sensor() {
        assert_eq!(set("sensor TT-101 forzar 78").sim.forced, Some(78.0));
        assert_eq!(set("sensor tt-101 ruido 0,2").noise, 0.2);
        let s = set("sensor TT-101 latencia 200 50");
        assert_eq!((s.sim.latency_ms, s.sim.jitter_ms), (200.0, 50.0));
        assert_eq!(
            set("sensor TT-101 perfil seno 60 5 600").sim.profile,
            Some(Profile::Sine {
                mean: 60.0,
                amplitude: 5.0,
                period_s: 600.0
            })
        );
        assert!(set("sensor TT-101 normal").sim.is_default());
        let p = parse_profile("escalon 1 2,5 30");
        assert_eq!(
            parse_profile(&profile_text(p.clone().unwrap_or_default())),
            p
        );
        assert_eq!(parse_profile(""), Ok(None));
        let p = project();
        assert!(matches!(
            parse("sensor TT-101 falla congelado", &p),
            Ok(Request::Run(Command::SetSensorFault {
                fault: Some(SensorFault::Frozen),
                ..
            }))
        ));
        assert!(matches!(
            parse("sensor TT-101 falla quitar", &p),
            Ok(Request::Run(Command::SetSensorFault { fault: None, .. }))
        ));
        assert_eq!(
            parse("sensor TT-101 forzar x", &p),
            Err(ConsoleError::Invalid("x".into()))
        );
        assert!(matches!(parse("sensor TT-101", &p), Ok(Request::Read(_))));
    }
}
