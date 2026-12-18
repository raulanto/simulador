//! Consola de órdenes en texto: traduce una línea en español a un `Command` del dominio o a una
//! consulta. No ejecuta nada: quien la llama pasa el `Command` por `Plant::execute`, con la
//! misma validación de permisos e interbloqueos que los botones.

use thiserror::Error;

use crate::{Command, ElementId, Project, Stage};

/// Lo que pide una línea de la consola.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    /// Una orden del dominio.
    Run(Command),
    /// Estado de un equipo.
    Status(ElementId),
    /// Lectura de un sensor.
    Read(ElementId),
    /// Etapa actual y lo que falta para la siguiente.
    Stage,
    /// Alertas abiertas.
    Alerts,
    /// Control del reloj de simulación (no es del dominio).
    Sim(SimRequest),
    Help,
    /// Vacía la vista de la consola; la bitácora no se toca.
    Clear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimRequest {
    Start,
    Pause,
    /// Factor de velocidad pedido (1, 10 o 60).
    Speed(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConsoleError {
    #[error("orden desconocida «{0}»; escribe «ayuda»")]
    Unknown(String),
    #[error("falta {0}")]
    Missing(&'static str),
    #[error("no hay ningún equipo ni sensor «{0}»")]
    UnknownTag(String),
    #[error("no hay ninguna secuencia «{0}»")]
    UnknownSequence(String),
    #[error("valor no válido «{0}»")]
    Invalid(String),
}

/// Órdenes con su descripción, para «ayuda» y el autocompletado.
pub const HELP: [(&str, &str); 14] = [
    ("encender TAG", "enciende un equipo"),
    ("apagar TAG", "apaga un equipo"),
    ("estado TAG", "estado del equipo y su bloqueo"),
    ("leer TAG", "lectura de un sensor"),
    ("falla TAG", "simula una falla (modo prueba)"),
    ("restablecer TAG", "restablece la falla"),
    (
        "secuencia iniciar NOMBRE",
        "también pausar, reanudar, continuar, abortar",
    ),
    ("etapa", "etapa actual; «etapa forzar E3» la fuerza"),
    ("alertas", "alertas abiertas"),
    ("sim iniciar", "también pausar y «sim velocidad 10»"),
    ("paro", "paro de emergencia; «paro restablecer» lo quita"),
    ("deshacer", "también rehacer"),
    ("limpiar", "vacía esta consola"),
    ("ayuda", "esta lista"),
];

const WORDS: [&str; 16] = [
    "encender",
    "apagar",
    "estado",
    "leer",
    "falla",
    "restablecer",
    "secuencia",
    "etapa",
    "alertas",
    "sim",
    "paro",
    "deshacer",
    "rehacer",
    "limpiar",
    "ayuda",
    "forzar",
];

pub fn parse(line: &str, project: &Project) -> Result<Request, ConsoleError> {
    let mut words = line.split_whitespace();
    let Some(verb) = words.next() else {
        return Err(ConsoleError::Missing("una orden"));
    };
    let rest: Vec<&str> = words.collect();
    let arg = rest.first().copied();
    let equipment = |what| -> Result<ElementId, ConsoleError> {
        let tag = arg.ok_or(ConsoleError::Missing(what))?;
        project
            .equipment
            .iter()
            .find(|e| e.tag.eq_ignore_ascii_case(tag))
            .map(|e| e.id.clone())
            .ok_or_else(|| ConsoleError::UnknownTag(tag.into()))
    };
    let run = |c| Ok(Request::Run(c));
    match verb.to_lowercase().as_str() {
        "encender" => run(Command::TurnOn {
            equipment_id: equipment("el equipo")?,
        }),
        "apagar" => run(Command::TurnOff {
            equipment_id: equipment("el equipo")?,
        }),
        "falla" => run(Command::InjectFault {
            equipment_id: equipment("el equipo")?,
        }),
        "restablecer" => run(Command::ResetFault {
            equipment_id: equipment("el equipo")?,
        }),
        "estado" => Ok(Request::Status(equipment("el equipo")?)),
        "leer" => {
            let tag = arg.ok_or(ConsoleError::Missing("el sensor"))?;
            project
                .sensors
                .iter()
                .find(|s| s.tag.eq_ignore_ascii_case(tag))
                .map(|s| Request::Read(s.id.clone()))
                .ok_or_else(|| ConsoleError::UnknownTag(tag.into()))
        }
        "secuencia" => sequence(&rest, project),
        "etapa" => match rest.as_slice() {
            [] => Ok(Request::Stage),
            ["forzar", code] => Stage::ALL
                .into_iter()
                .find(|s| s.code().eq_ignore_ascii_case(code))
                .map(|stage| Request::Run(Command::ForceStage { stage }))
                .ok_or_else(|| ConsoleError::Invalid((*code).into())),
            ["forzar"] => Err(ConsoleError::Missing("la etapa (E0 a E9)")),
            [other, ..] => Err(ConsoleError::Invalid((*other).into())),
        },
        "alertas" => Ok(Request::Alerts),
        "sim" => match rest.as_slice() {
            ["iniciar"] => Ok(Request::Sim(SimRequest::Start)),
            ["pausar"] => Ok(Request::Sim(SimRequest::Pause)),
            ["velocidad", n] => match n.trim_start_matches(['x', '×']).parse() {
                Ok(f @ (1 | 10 | 60)) => Ok(Request::Sim(SimRequest::Speed(f))),
                _ => Err(ConsoleError::Invalid((*n).into())),
            },
            [] => Err(ConsoleError::Missing("iniciar, pausar o velocidad")),
            [other, ..] => Err(ConsoleError::Invalid((*other).into())),
        },
        "paro" => match rest.as_slice() {
            [] => run(Command::EmergencyStop),
            ["restablecer"] => run(Command::ResetEmergency),
            [other, ..] => Err(ConsoleError::Invalid((*other).into())),
        },
        "deshacer" => run(Command::Undo),
        "rehacer" => run(Command::Redo),
        "limpiar" => Ok(Request::Clear),
        "ayuda" | "?" => Ok(Request::Help),
        other => Err(ConsoleError::Unknown(other.into())),
    }
}

fn sequence(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    let run = |c| Ok(Request::Run(c));
    match rest {
        ["iniciar", name @ ..] if !name.is_empty() => {
            let name = name.join(" ");
            project
                .sequences
                .iter()
                .find(|s| s.name.to_lowercase() == name.to_lowercase())
                .map(|s| {
                    Request::Run(Command::StartSequence {
                        sequence_id: s.id.clone(),
                    })
                })
                .ok_or(ConsoleError::UnknownSequence(name))
        }
        ["iniciar"] => Err(ConsoleError::Missing("el nombre de la secuencia")),
        ["pausar"] => run(Command::PauseSequence),
        ["reanudar"] => run(Command::ResumeSequence),
        ["continuar"] => run(Command::ContinueSequence),
        ["abortar"] => run(Command::AbortSequence),
        [] => Err(ConsoleError::Missing(
            "iniciar, pausar, reanudar, continuar o abortar",
        )),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

/// Completa la última palabra con una orden o un tag; `None` si no hay una sola opción.
pub fn complete(line: &str, project: &Project) -> Option<String> {
    let start = line.rfind(' ').map_or(0, |i| i + 1);
    let (head, last) = line.split_at(start);
    if last.is_empty() {
        return None;
    }
    let tags = project
        .equipment
        .iter()
        .map(|e| e.tag.as_str())
        .chain(project.sensors.iter().map(|s| s.tag.as_str()));
    let pool: Vec<&str> = if start == 0 {
        WORDS.to_vec()
    } else {
        tags.collect()
    };
    let low = last.to_lowercase();
    let mut hits = pool
        .into_iter()
        .filter(|w| w.to_lowercase().starts_with(&low));
    match (hits.next(), hits.next()) {
        (Some(only), None) => Some(format!("{head}{only} ")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sequence;
    use crate::test_support::project;

    #[test]
    fn turns_equipment_on_by_tag_in_any_case() {
        let p = project();
        let Ok(Request::Run(Command::TurnOn { equipment_id })) = parse("Encender tk-101", &p)
        else {
            panic!("debió encender");
        };
        assert_eq!(
            p.equipment(&equipment_id).map(|e| e.tag.as_str()),
            Some("TK-101")
        );
    }

    #[test]
    fn reports_unknown_tags_and_orders() {
        let p = project();
        assert_eq!(
            parse("apagar XX-9", &p),
            Err(ConsoleError::UnknownTag("XX-9".into()))
        );
        assert_eq!(
            parse("volar", &p),
            Err(ConsoleError::Unknown("volar".into()))
        );
        assert_eq!(
            parse("encender", &p),
            Err(ConsoleError::Missing("el equipo"))
        );
    }

    #[test]
    fn parses_stage_sim_and_stop() {
        let p = project();
        assert_eq!(
            parse("etapa forzar e3", &p),
            Ok(Request::Run(Command::ForceStage {
                stage: Stage::E3Lautering
            }))
        );
        assert_eq!(
            parse("sim velocidad x10", &p),
            Ok(Request::Sim(SimRequest::Speed(10)))
        );
        assert!(parse("sim velocidad 7", &p).is_err());
        assert_eq!(parse("paro", &p), Ok(Request::Run(Command::EmergencyStop)));
    }

    #[test]
    fn starts_a_sequence_by_its_full_name() {
        let mut p = project();
        p.sequences.push(Sequence {
            id: ElementId::new("coccion"),
            name: "Cocción completa".into(),
            steps: vec![],
        });
        let seq = &p.sequences[0];
        let line = format!("secuencia iniciar {}", seq.name.to_uppercase());
        assert_eq!(
            parse(&line, &p),
            Ok(Request::Run(Command::StartSequence {
                sequence_id: seq.id.clone()
            }))
        );
    }

    #[test]
    fn completes_orders_and_tags() {
        let p = project();
        assert_eq!(complete("enc", &p).as_deref(), Some("encender "));
        assert_eq!(
            complete("encender tk-10", &p),
            None,
            "dos ollas empiezan así"
        );
        assert_eq!(complete("leer tt", &p).as_deref(), Some("leer TT-101 "));
    }
}
