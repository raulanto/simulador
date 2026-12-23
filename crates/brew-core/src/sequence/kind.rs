//! Qué es un nodo del diagrama: una forma de diagrama de flujo (ISO 5807) o un módulo de
//! simulación de entidades al estilo Arena. Cambia cómo se ejecuta y cómo se dibuja.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StepKind {
    // Formas ISO 5807.
    /// Proceso (rectángulo): acciona equipos y espera su condición.
    #[default]
    Process,
    /// Decisión (rombo): evalúa una vez, «Sí» → `next`, «No» → `fail_to`.
    Decision,
    /// Decisión con candado: espera a alguien con «Autorizar equipo crítico».
    Authorization,
    /// Entrada o salida de datos (paralelogramo): lectura de sensor; espera su condición.
    Data,
    /// Entrada manual (trapecio): el operador captura datos y continúa.
    ManualInput,
    /// Documento (borde ondulado): deja un registro en la bitácora.
    Document,
    /// Proceso predefinido (dobles barras): ejecuta otra secuencia y vuelve.
    Predefined,
    /// Retardo (forma D): espera un tiempo.
    Delay,
    /// Preparación (hexágono): configura equipos antes de un proceso.
    Preparation,
    /// Almacenamiento (cilindro): existencias del almacén; guarda o comprueba material.
    Storage,
    /// Conector (círculo): solo une flechas.
    Connector,
    /// Conector fuera de página: el proceso sigue en otro diagrama.
    OffPage,
    // Módulos estilo Arena.
    /// Llegada de entidades (lotes de material de un proveedor).
    Create,
    /// Usa un recurso un tiempo con distribución; las entidades hacen cola.
    Module,
    /// Decide por probabilidad o por condición.
    Decide,
    /// Asigna atributos a la entidad.
    Assign,
    /// Cuenta o suma para los KPIs.
    Record,
    /// Agrupa entidades y reserva la receta de un lote de producción.
    Batch,
    /// Separa una entidad en varias.
    Separate,
    /// Salida de la entidad: consumida, rechazada o devuelta.
    Dispose,
    /// Pide un viaje a la flota (ADR 0015) y espera a que llegue; sin ruta sale por «No».
    Transport,
}

impl StepKind {
    pub const ISO: [StepKind; 12] = [
        Self::Process,
        Self::Decision,
        Self::Authorization,
        Self::Data,
        Self::ManualInput,
        Self::Document,
        Self::Predefined,
        Self::Delay,
        Self::Preparation,
        Self::Storage,
        Self::Connector,
        Self::OffPage,
    ];
    pub const ARENA: [StepKind; 9] = [
        Self::Create,
        Self::Module,
        Self::Decide,
        Self::Assign,
        Self::Record,
        Self::Batch,
        Self::Separate,
        Self::Dispose,
        Self::Transport,
    ];

    pub fn all() -> impl Iterator<Item = StepKind> {
        Self::ISO.into_iter().chain(Self::ARENA)
    }

    pub fn is_arena(self) -> bool {
        Self::ARENA.contains(&self)
    }

    /// Sale por dos ramas (rombo).
    pub fn branches(self) -> bool {
        matches!(self, Self::Decision | Self::Decide)
    }

    /// Acciona equipos al entrar.
    pub fn acts(self) -> bool {
        matches!(self, Self::Process | Self::Preparation)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Process => "Proceso",
            Self::Decision => "Decisión",
            Self::Authorization => "Autorización",
            Self::Data => "Lectura de datos",
            Self::ManualInput => "Entrada manual",
            Self::Document => "Documento",
            Self::Predefined => "Proceso predefinido",
            Self::Delay => "Retardo",
            Self::Preparation => "Preparación",
            Self::Storage => "Almacenamiento",
            Self::Connector => "Conector",
            Self::OffPage => "Conector fuera de página",
            Self::Create => "Create · llegada",
            Self::Module => "Process · recurso",
            Self::Decide => "Decide",
            Self::Assign => "Assign · atributos",
            Self::Record => "Record · contar",
            Self::Batch => "Batch · agrupar",
            Self::Separate => "Separate · separar",
            Self::Dispose => "Dispose · salida",
            Self::Transport => "Transport · viaje",
        }
    }
}
