//! Por qué se rechaza un comando, en español.

use thiserror::Error;

use crate::id::ElementId;
use crate::materials::MaterialError;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum CommandError {
    #[error("equipo inexistente: {0}")]
    UnknownEquipment(ElementId),
    #[error("{id} no puede pasar de «{from}» a «{to}»")]
    InvalidTransition {
        id: ElementId,
        from: &'static str,
        to: &'static str,
    },
    #[error("{0} está encendido: apágalo antes de quitarlo")]
    EquipmentRunning(ElementId),
    #[error("conexión inexistente: {0}")]
    UnknownConnection(ElementId),
    #[error("puerto inexistente: {0}.{1}")]
    UnknownPort(ElementId, String),
    #[error("solo se une una salida con una entrada del mismo tipo, en equipos distintos")]
    IncompatiblePorts,
    #[error("la entrada {0}.{1} ya tiene una conexión")]
    InputTaken(ElementId, String),
    #[error("no hay nada que deshacer")]
    NothingToUndo,
    #[error("no hay nada que rehacer")]
    NothingToRedo,
    #[error("{0} bloqueado: {1}")]
    Interlock(ElementId, String),
    #[error("paro de emergencia activo: restablécelo antes de operar")]
    EmergencyActive,
    #[error("modo real sin hardware: no se opera en la fase 1")]
    RealMode,
    #[error("alerta inexistente: {0}")]
    UnknownAlert(ElementId),
    #[error("la alerta {0} no está activa")]
    AlertNotActive(ElementId),
    #[error("secuencia inexistente: {0}")]
    UnknownSequence(ElementId),
    #[error("ya hay una secuencia en marcha")]
    SequenceBusy,
    #[error("la secuencia no está «{0}»")]
    SequenceNotIn(&'static str),
    #[error("{0} no está en falla")]
    NotFaulted(ElementId),
    #[error("secuencia inválida: {0}")]
    InvalidSequence(String),
    #[error("sensor inexistente: {0}")]
    UnknownSensor(ElementId),
    #[error("parámetro inválido: {0}")]
    InvalidParameter(String),
    #[error("{0} está bloqueado en el plano: desbloquéalo para cambiarlo")]
    Locked(String),
    #[error("estilo inválido: {0}")]
    InvalidStyle(&'static str),
    #[error("la etiqueta «{0}» está vacía o ya existe")]
    InvalidTag(String),
    #[error("el orden debe incluir cada equipo una sola vez")]
    InvalidOrder,
    #[error("medidas inválidas: deben ser números y el tamaño mayor que 0")]
    InvalidFrame,
    #[error("no hay cambios que aplicar")]
    EmptyBatch,
    // Fase 1d.
    #[error("usuario desconocido: {0}")]
    UnknownUser(String),
    #[error("{user} no tiene permiso para «{permission}»")]
    Denied {
        user: String,
        permission: &'static str,
    },
    #[error(transparent)]
    Material(#[from] MaterialError),
    #[error("receta inexistente: {0}")]
    UnknownRecipe(ElementId),
    #[error("lote de producción inexistente: {0}")]
    UnknownBatch(ElementId),
    #[error("ya hay un lote abierto: {0}")]
    BatchOpen(String),
    #[error("el lote {0} no está abierto")]
    BatchNotOpen(String),
    #[error("solo se puede {0}")]
    WrongStage(&'static str),
    #[error("solicitud inexistente o ya resuelta: {0}")]
    UnknownRequest(ElementId),
    #[error("rol inexistente: {0}")]
    UnknownRole(ElementId),
    #[error("el usuario {0} ya existe o su nombre está vacío")]
    InvalidUser(String),
    #[error("sin al menos un rol con «Gestionar usuarios» nadie podría administrar")]
    LastAdmin,
    #[error("interbloqueo inexistente: {0}")]
    UnknownInterlock(ElementId),
    #[error("{0}")]
    Interlocked(String),
}
