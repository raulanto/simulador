//! Consola de órdenes en texto: traduce una línea en español a un `Command` del dominio o a una
//! consulta. No ejecuta nada: quien la llama pasa el `Command` por `Plant::execute`, con la
//! misma validación de permisos e interbloqueos que los botones.

use thiserror::Error;

mod cost;
mod experiment;
mod formula;
mod history;
mod manufacturing;
mod packaging;
mod sensor;
mod stats;
mod supply;
mod transport;

pub use cost::cost_answer;
pub use formula::{formula_answer, variable_answer};
pub use history::HistoryRequest;
pub use manufacturing::{maintenance_answer, oee_answer};
pub use packaging::answer as packaging_answer;
pub use stats::answer as stats_answer;
pub use supply::{inventory_answer, purchases_answer};
pub use transport::{fleet_answer, routes_answer};
mod store;

pub use sensor::{parse_profile, profile_text};

use crate::{Command, ElementId, Project, UserId};

/// Lo que pide una línea de la consola.
#[derive(Debug, Clone, PartialEq)]
// Vive lo que dura una orden escrita; no vale la pena guardar el comando en una caja.
#[allow(clippy::large_enum_variant)]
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
    /// Abre el editor de diagrama de una secuencia (lo hace la interfaz).
    EditSequence(ElementId),
    /// Existencias de un material o de todos, con sus avisos.
    Stock(Option<ElementId>),
    /// Lote de producción abierto y sus reservas.
    Batch,
    /// Trazabilidad de un lote interno, del proveedor o de producción.
    Trace(String),
    /// Usuario activo; con id, cambia a ese usuario (lo hace la interfaz).
    User(Option<UserId>),
    /// Solicitudes de autorización pendientes.
    Requests,
    /// Corre las réplicas de un experimento (lo hace la interfaz, en hilos aparte).
    RunExperiment(ElementId),
    /// Avance de la corrida en marcha y la última corrida de cada experimento.
    ExperimentStatus,
    /// Reporte de estadísticas; con tag, solo ese recurso (equipo o nodo).
    Stats(Option<String>),
    /// Historial guardado en la base (ADR 0009).
    History(HistoryRequest),
    /// Evalúa una fórmula (ADR 0010).
    Formula(String),
    /// Una variable del proyecto, o todas.
    Variable(Option<String>),
    /// Costo de la corrida, o de un lote por su código («lote» es el abierto o el último).
    Costs(Option<String>),
    /// OEE de todos los equipos o de uno, por id (ADR 0012).
    Oee(Option<String>),
    /// Órdenes, planes, técnicos y turnos.
    Maintenance,
    /// Estado de la línea de envasado (ADR 0013).
    Packaging,
    /// Nivel y servicio de los materiales con política, o de uno (ADR 0014).
    Inventory(Option<String>),
    /// Órdenes de compra de la corrida.
    Purchases,
    /// Vehículos, bandas y flota (ADR 0015).
    Fleet,
    /// La red, o la ruta más corta entre dos nodos.
    Routes(Option<(String, String)>),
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
    #[error("no hay ninguna receta «{0}»")]
    UnknownRecipe(String),
    #[error("el módulo «{0}» está apagado: enciéndelo en Configuración › Módulos")]
    ModuleOff(&'static str),
}

/// Órdenes con su descripción, para «ayuda» y el autocompletado.
pub const HELP: [(&str, &str); 39] = [
    ("encender TAG", "enciende un equipo"),
    ("apagar TAG", "apaga un equipo"),
    ("estado TAG", "estado del equipo y su bloqueo"),
    ("leer TAG", "lectura de un sensor"),
    ("falla TAG", "simula una falla (modo prueba)"),
    (
        "sensor TAG forzar 78",
        "también soltar, ruido σ, deriva X/h, latencia MS [JITTER], perdida 0,1, periodo S, picos P TAM, normal",
    ),
    (
        "sensor TAG perfil seno 60 5 600",
        "también constante V, rampa DESDE /S, escalon A B SEG, diario MEDIA AMP, quitar; «sensor TAG falla congelado» o «… falla quitar»",
    ),
    ("restablecer TAG", "restablece la falla"),
    (
        "secuencia iniciar NOMBRE",
        "también editar NOMBRE, pausar, reanudar, continuar, abortar",
    ),
    ("etapa", "etapa actual; «etapa forzar E3» la fuerza"),
    ("alertas", "alertas abiertas"),
    ("sim iniciar", "también pausar y «sim velocidad 10»"),
    ("paro", "paro de emergencia; «paro restablecer» lo quita"),
    ("deshacer", "también rehacer"),
    ("stock", "existencias; «stock MAL-001» de un material"),
    (
        "recibir MAT CANT LOTE DOC",
        "recepción; opcional «caduca AAAA-MM-DD» y «en UBICACIÓN»",
    ),
    (
        "inspeccionar L-0001 aprobar",
        "también cuarentena o rechazar, y notas",
    ),
    (
        "ajustar L-0001 -0,5 MOTIVO",
        "ajuste con motivo obligatorio",
    ),
    ("devolver L-0001 2 MOTIVO", "devolución al proveedor"),
    (
        "transferir L-0001 a UBICACIÓN [MOTIVO]",
        "traspaso del lote entero (código o nombre de la ubicación)",
    ),
    (
        "lote",
        "lote abierto; «lote crear», «lote cerrar», «lote cancelar»",
    ),
    ("traza LOTE", "de dónde vino o a dónde fue un lote"),
    ("usuario", "usuario activo; «usuario supervisor» cambia"),
    ("autorizar", "solicitudes; «autorizar S-001» o «… rechazar»"),
    (
        "experimento ejecutar NOMBRE",
        "corre sus réplicas sin ventana; «experimento estado» muestra el avance",
    ),
    (
        "estadisticas",
        "reporte de la corrida; «estadisticas recurso P-101» de un equipo o nodo",
    ),
    (
        "historial",
        "«historial corridas», «historial exportar CORRIDA», «historial tag TT-101 2026-12-22 2026-12-23»",
    ),
    (
        "formula =PROMEDIO(TAG(\"TT-101\";\"promedio\");70)",
        "evalúa una fórmula con la planta como está (también una línea que empieza con «=»)",
    ),
    (
        "variable NOMBRE",
        "una variable del proyecto con su valor y quién la usa",
    ),
    (
        "costos [lote B-0001]",
        "costo de la corrida, o de un lote, con su desglose y su costo por litro",
    ),
    (
        "oee [TAG]",
        "OEE con disponibilidad, rendimiento y calidad, y el Pareto de paros",
    ),
    (
        "mantenimiento [hacer PLAN]",
        "órdenes, planes, técnicos y turnos; «hacer» lanza un preventivo ya",
    ),
    (
        "envasado [estado | iniciar [L] | parar]",
        "línea de envasado máquina por máquina, lo producido y el costo por botella",
    ),
    (
        "inventario [MATERIAL]",
        "nivel, punto de reorden, cobertura, fill rate y quiebres por material",
    ),
    (
        "compras [pedir MATERIAL [CANTIDAD]]",
        "órdenes de compra de la corrida; «pedir» coloca una a mano",
    ),
    (
        "flota",
        "vehículos y bandas: estado, viajes, distancia, utilización y espera",
    ),
    (
        "rutas [A B | viaje A B [QUÉ]]",
        "la red, la ruta más corta de A a B, o pedir un viaje a mano",
    ),
    ("limpiar", "vacía esta consola"),
    ("ayuda", "esta lista"),
];

const WORDS: [&str; 42] = [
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
    "stock",
    "recibir",
    "inspeccionar",
    "ajustar",
    "devolver",
    "transferir",
    "lote",
    "traza",
    "usuario",
    "autorizar",
    "sensor",
    "experimento",
    "estadisticas",
    "estadísticas",
    "historial",
    "formula",
    "fórmula",
    "variable",
    "costos",
    "oee",
    "mantenimiento",
    "envasado",
    "inventario",
    "compras",
    "flota",
    "rutas",
];

pub fn parse(line: &str, project: &Project) -> Result<Request, ConsoleError> {
    if let Some(r) = formula::parse_line(line) {
        return r;
    }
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
    let verb = verb.to_lowercase();
    if let Some(m) = crate::modules::owner_of_command(&verb)
        && !project.module_on(m)
    {
        return Err(ConsoleError::ModuleOff(m.name()));
    }
    if let Some(r) = store::parse(&verb, &rest, project) {
        return r;
    }
    match verb.as_str() {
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
        "experimento" => experiment::parse(&rest, project),
        "estadisticas" | "estadísticas" => stats::parse(&rest, project),
        "historial" => history::parse(&rest, project),
        "variable" => formula::parse_variable(&rest, project),
        "costos" | "costo" => cost::parse(&rest, project),
        "oee" => manufacturing::parse_oee(&rest, project),
        "mantenimiento" => manufacturing::parse_maintenance(&rest, project),
        "envasado" => packaging::parse(&rest),
        "inventario" => supply::parse_inventory(&rest),
        "compras" => supply::parse_purchases(&rest),
        "flota" => Ok(Request::Fleet),
        "rutas" => transport::parse_routes(&rest),
        "sensor" => sensor::parse(&rest, project),
        "etapa" => match rest.as_slice() {
            [] => Ok(Request::Stage),
            ["forzar", code] => project
                .stage_by_code(code)
                .map(|stage| Request::Run(Command::ForceStage { stage }))
                .ok_or_else(|| ConsoleError::Invalid((*code).into())),
            ["forzar"] => Err(ConsoleError::Missing("el código de la etapa")),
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
        ["editar", name @ ..] if !name.is_empty() => {
            let name = name.join(" ");
            project
                .sequences
                .iter()
                .find(|s| s.name.to_lowercase() == name.to_lowercase())
                .map(|s| Request::EditSequence(s.id.clone()))
                .ok_or(ConsoleError::UnknownSequence(name))
        }
        ["iniciar"] | ["editar"] => Err(ConsoleError::Missing("el nombre de la secuencia")),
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
mod tests;
