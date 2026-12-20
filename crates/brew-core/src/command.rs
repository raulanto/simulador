//! Comandos del usuario. La interfaz solo los construye; `Plant` los valida.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::auth::AuthCommand;
use crate::connection::PortRef;
use crate::id::ElementId;
use crate::materials::{InventoryCommand, MaterialError};
use crate::production::BatchCommand;
use crate::project::Mode;
use crate::sensor::{Sensor, SensorFault};
use crate::sequence::Sequence;
use crate::stage::Stage;
use crate::style::{Constraints, PipeStyle, Style};
use crate::units::{PositionMm, SizeMm};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Command {
    TurnOn {
        equipment_id: ElementId,
    },
    TurnOff {
        equipment_id: ElementId,
    },
    /// Cambio del plano; se puede deshacer.
    Edit(EditCommand),
    Undo,
    Redo,
    AcknowledgeAlert {
        alert_id: ElementId,
    },
    /// Pasa a una etapa sin esperar sus condiciones. Requerirá permiso de supervisor (fase 1d).
    ForceStage {
        stage: Stage,
    },
    StartSequence {
        sequence_id: ElementId,
    },
    PauseSequence,
    ResumeSequence,
    /// El operador da por resuelto el paso que pidió intervención y sigue con el siguiente.
    ContinueSequence,
    AbortSequence,
    EmergencyStop,
    ResetEmergency,
    /// Solo en modo prueba: simula una falla del equipo.
    InjectFault {
        equipment_id: ElementId,
    },
    ResetFault {
        equipment_id: ElementId,
    },
    /// Solo en modo prueba: simula una falla del instrumento (NE 43 / NE 107); `None` la quita.
    SetSensorFault {
        sensor_id: ElementId,
        fault: Option<SensorFault>,
    },
    SetMode {
        mode: Mode,
    },
    /// Vuelve a E0 con todo apagado y sin alertas; la bitácora se conserva.
    ResetSimulation,
    // Fase 1d.
    Inventory(InventoryCommand),
    Batch(BatchCommand),
    Auth(AuthCommand),
}

/// Edición del plano. Posiciones y tamaños en mm; se ajustan a la cuadrícula.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EditCommand {
    /// Un equipo nuevo del tipo de catálogo `component_id`.
    AddEquipment {
        component_id: ElementId,
        position: PositionMm,
    },
    /// Crea o reemplaza (por id) un tipo del catálogo del proyecto.
    SetComponentType {
        component: Box<crate::catalog::ComponentType>,
    },
    /// Borra un tipo del catálogo que ningún equipo use.
    RemoveComponentType {
        component_id: ElementId,
    },
    /// Crea o reemplaza un tipo de instrumento del catálogo (por id).
    SetInstrumentType {
        instrument: Box<crate::catalog::InstrumentType>,
    },
    /// Borra un tipo de instrumento que ningún sensor use.
    RemoveInstrumentType {
        instrument_id: ElementId,
    },
    /// Monta un sensor nuevo de ese tipo en el equipo; el tag ISA-5.1 sale del equipo.
    AddSensor {
        instrument_id: ElementId,
        equipment_id: ElementId,
    },
    /// Quita un sensor que ninguna regla, interbloqueo ni secuencia use.
    RemoveSensor {
        sensor_id: ElementId,
    },
    /// Nombre y configuración del proyecto.
    SetProjectInfo {
        name: String,
        settings: Box<crate::settings::Settings>,
    },
    RemoveEquipment {
        equipment_id: ElementId,
    },
    MoveEquipment {
        equipment_id: ElementId,
        to: PositionMm,
    },
    ResizeEquipment {
        equipment_id: ElementId,
        size: SizeMm,
    },
    Connect {
        from: PortRef,
        to: PortRef,
    },
    Disconnect {
        connection_id: ElementId,
    },
    /// Crea o reemplaza una secuencia (por id).
    SetSequence {
        sequence: Sequence,
    },
    RemoveSequence {
        sequence_id: ElementId,
    },
    /// Reemplaza los parámetros de un sensor (umbrales, rango, ruido…), por id.
    SetSensor {
        sensor: Sensor,
    },
    /// Potencia nominal de un equipo en W; `None` si no consume.
    SetPower {
        equipment_id: ElementId,
        power_w: Option<f64>,
    },
    /// Posición y tamaño exactos, sin ajustar a la cuadrícula (campos numéricos, flechas).
    SetFrame {
        equipment_id: ElementId,
        position: PositionMm,
        size: SizeMm,
    },
    SetStyle {
        equipment_id: ElementId,
        style: Style,
    },
    /// Cambia la etiqueta visible (`TK-101`); debe ser única.
    Rename {
        equipment_id: ElementId,
        tag: String,
    },
    SetConstraints {
        equipment_id: ElementId,
        constraints: Option<Constraints>,
    },
    SetPipeStyle {
        connection_id: ElementId,
        style: PipeStyle,
    },
    /// Orden de dibujo de todos los equipos, del fondo al frente.
    Restack {
        order: Vec<ElementId>,
    },
    /// Copia el equipo (sin sensores ni tuberías) desplazado `offset` mm.
    Duplicate {
        equipment_id: ElementId,
        offset: PositionMm,
    },
    /// Varios cambios que se aplican, se deshacen y se registran juntos (alinear, pegar…).
    Batch {
        label: String,
        commands: Vec<EditCommand>,
    },
}

impl Command {
    /// Elemento al que va dirigido, para la bitácora de un rechazo.
    pub fn subject(&self) -> Option<&ElementId> {
        match self {
            Self::TurnOn { equipment_id }
            | Self::TurnOff { equipment_id }
            | Self::InjectFault { equipment_id }
            | Self::ResetFault { equipment_id } => Some(equipment_id),
            Self::SetSensorFault { sensor_id, .. } => Some(sensor_id),
            Self::StartSequence { sequence_id } => Some(sequence_id),
            Self::Edit(edit) => edit.subject(),
            Self::Inventory(i) => i.subject(),
            Self::Batch(b) => b.subject(),
            _ => None,
        }
    }
}

impl EditCommand {
    pub fn subject(&self) -> Option<&ElementId> {
        match self {
            Self::RemoveEquipment { equipment_id }
            | Self::MoveEquipment { equipment_id, .. }
            | Self::ResizeEquipment { equipment_id, .. }
            | Self::SetFrame { equipment_id, .. }
            | Self::SetStyle { equipment_id, .. }
            | Self::Rename { equipment_id, .. }
            | Self::SetConstraints { equipment_id, .. }
            | Self::Duplicate { equipment_id, .. } => Some(equipment_id),
            Self::SetPipeStyle { connection_id, .. } => Some(connection_id),
            Self::Batch { commands, .. } => commands.first().and_then(Self::subject),
            Self::Restack { .. } => None,
            Self::Connect { from, .. } => Some(&from.element_id),
            Self::Disconnect { connection_id } => Some(connection_id),
            Self::SetSequence { sequence } => Some(&sequence.id),
            Self::RemoveSequence { sequence_id } => Some(sequence_id),
            Self::SetSensor { sensor } => Some(&sensor.id),
            Self::SetPower { equipment_id, .. } => Some(equipment_id),
            Self::AddEquipment { .. } => None,
            Self::SetComponentType { component } => Some(&component.id),
            Self::RemoveComponentType { component_id } => Some(component_id),
            Self::SetInstrumentType { instrument } => Some(&instrument.id),
            Self::RemoveInstrumentType { instrument_id } => Some(instrument_id),
            Self::AddSensor { equipment_id, .. } => Some(equipment_id),
            Self::RemoveSensor { sensor_id } => Some(sensor_id),
            Self::SetProjectInfo { .. } => None,
        }
    }
}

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
}
