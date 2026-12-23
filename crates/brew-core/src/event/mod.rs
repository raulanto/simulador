//! Eventos: todo cambio de estado deja uno.

mod access;
mod describe;
mod manufacturing;
mod material;
mod packaging;
mod piping;
mod safety;
mod supply;
mod transport;

pub use access::AccessEvent;
pub use manufacturing::ManufacturingEvent;
pub use material::{BatchEvent, MaterialEvent};
pub use packaging::PackagingEvent;
pub use piping::PipingEvent;
pub use safety::SafetyEvent;
pub use supply::SupplyEvent;
pub use transport::TransportEvent;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::connection::PortRef;
use crate::equipment::EquipmentState;
use crate::id::ElementId;
use crate::project::Mode;
use crate::stage::Stage;
use crate::units::{PositionMm, SizeMm};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "Información",
            Self::Warning => "Advertencia",
            Self::Critical => "Crítica",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(pub String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    ProjectLoaded {
        name: String,
    },
    EquipmentStateChanged {
        from: EquipmentState,
        to: EquipmentState,
    },
    CommandRejected {
        reason: String,
    },
    // Plano.
    EquipmentAdded {
        tag: String,
    },
    EquipmentRemoved {
        tag: String,
    },
    EquipmentMoved {
        from: PositionMm,
        to: PositionMm,
    },
    EquipmentResized {
        from: SizeMm,
        to: SizeMm,
    },
    Connected {
        from: PortRef,
        to: PortRef,
    },
    Disconnected {
        from: PortRef,
        to: PortRef,
    },
    SequenceSaved {
        name: String,
    },
    EquipmentFramed {
        position: PositionMm,
        size: SizeMm,
    },
    StyleChanged,
    SensorChanged {
        tag: String,
    },
    PowerChanged {
        from: Option<f64>,
        to: Option<f64>,
    },
    SequenceRemoved {
        name: String,
    },
    ComponentTypeSaved {
        name: String,
    },
    ProjectInfoChanged {
        name: String,
    },
    ComponentTypeRemoved {
        name: String,
    },
    InstrumentTypeSaved {
        name: String,
    },
    InstrumentTypeRemoved {
        name: String,
    },
    /// Sensor montado en un equipo.
    SensorMounted {
        tag: String,
        on: String,
    },
    SensorUnmounted {
        tag: String,
    },
    Renamed {
        from: String,
        to: String,
    },
    ConstraintsChanged,
    /// DN de los puertos de un equipo.
    PortsChanged,
    /// Anclado a un recipiente (`None`: suelto).
    Anchored {
        host: Option<ElementId>,
    },
    PipeStyleChanged,
    Restacked,
    /// Varios cambios del plano en uno.
    Grouped {
        label: String,
        count: usize,
    },
    /// Un cambio del plano revertido con Deshacer; lleva el evento del cambio aplicado.
    Undone(Box<EventKind>),
    Redone(Box<EventKind>),
    // Alertas.
    AlertRaised {
        alert_id: ElementId,
        severity: Severity,
        value: f64,
        threshold: f64,
        /// Límite (`H`, `LL`…) o diagnóstico (`NE 107 F`).
        #[serde(default)]
        source: String,
    },
    AlertAcknowledged {
        alert_id: ElementId,
    },
    AlertResolved {
        alert_id: ElementId,
    },
    /// La condición desapareció sin que nadie reconociera la alerta (ISA-18.2).
    AlertReturned {
        alert_id: ElementId,
    },
    // Interbloqueos y seguridad.
    InterlockTripped {
        reason: String,
    },
    InterlockCleared,
    EmergencyStop,
    EmergencyReset,
    FaultInjected,
    FaultReset,
    /// Falla simulada de un instrumento; `None`, quitada.
    SensorFaultSet {
        fault: Option<crate::sensor::SensorFault>,
    },
    ModeChanged {
        mode: Mode,
    },
    SimulationReset,
    /// Cambio del dibujo del P&ID (área, hoja, señal, anotación o guías), en palabras.
    DrawingChanged {
        label: String,
    },
    /// Cambio de la capa eléctrica (acometida, tablero o circuito), en palabras.
    ElectricalChanged {
        label: String,
    },
    /// Se guardó o quitó un experimento, o se registró una corrida.
    ExperimentsChanged {
        label: String,
    },
    /// Cambió la moneda o alguna tarifa de los costos.
    CostsChanged,
    /// Se encendieron o apagaron módulos (ADR 0016).
    ModulesChanged {
        label: String,
    },
    /// Se guardó o quitó una variable, una hoja o celdas.
    FormulasChanged {
        label: String,
    },
    /// La protección de un circuito disparó (a mano o por sobrecarga) y sus cargas se apagaron.
    CircuitTripped {
        reason: String,
        loads: Vec<String>,
    },
    CircuitReset,
    /// Almacén con sus ubicaciones guardado o quitado.
    WarehouseSaved {
        code: String,
    },
    WarehouseRemoved {
        code: String,
    },
    /// Clase de material guardada, quitada o puesta a un material (el origen).
    MaterialClassSaved {
        code: String,
    },
    MaterialClassRemoved {
        code: String,
    },
    MaterialClassAssigned {
        class: Option<ElementId>,
    },
    // Etapas.
    /// La lista de etapas del proyecto cambió; sus códigos en orden.
    StagesChanged {
        codes: Vec<String>,
    },
    StageChanged {
        from: Stage,
        to: Stage,
        forced: bool,
        /// «E0 · Preparación → E1 · Calentamiento de agua», con los nombres del proyecto.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
    },
    // Secuencias.
    SequenceStarted {
        name: String,
    },
    StepStarted {
        index: usize,
        label: String,
    },
    StepSkipped {
        index: usize,
        reason: String,
    },
    /// Salió por la rama «No» (decisión o `OnFail::Goto`).
    StepBranched {
        index: usize,
        reason: String,
    },
    /// El paso falló y se repite (`OnFail::Retry`).
    StepRetried {
        index: usize,
        attempt: u32,
        reason: String,
    },
    /// Lo que deja un nodo en la bitácora (documento, registro, almacén, conector).
    NodeNote {
        index: usize,
        text: String,
    },
    SequenceWaiting {
        reason: String,
    },
    SequencePaused,
    SequenceResumed,
    SequenceFinished,
    SequenceFailed {
        reason: String,
    },
    SequenceAborted {
        reason: String,
    },
    // Fase 1d: almacén, lotes de producción y accesos.
    Material(MaterialEvent),
    Batch(BatchEvent),
    Access(AccessEvent),
    Safety(SafetyEvent),
    Piping(PipingEvent),
    /// Fallas, mantenimiento y turnos (ADR 0012).
    Manufacturing(ManufacturingEvent),
    /// Línea de envasado (ADR 0013).
    Packaging(PackagingEvent),
    /// Inventario y compras (ADR 0014).
    Supply(SupplyEvent),
    /// Logística y transporte (ADR 0015).
    Transport(TransportEvent),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Orden de emisión, único dentro de la bitácora.
    pub seq: u64,
    pub source_id: ElementId,
    /// `None` en lo que hace la planta sola (alertas, disparos, secuencias).
    pub user_id: Option<UserId>,
    /// Tiempo de simulación en s.
    pub sim_time_s: f64,
    /// Hora de reloj, la pone quien llama (el motor no lee el reloj).
    pub wall_time: Timestamp,
    pub severity: Severity,
    pub kind: EventKind,
}

impl Event {
    /// Texto para la bitácora, en español.
    pub fn message(&self) -> String {
        self.kind.describe(&self.source_id)
    }
}
