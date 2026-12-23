//! Comandos del usuario. La interfaz solo los construye; `Plant` los valida.

mod error;

pub use error::CommandError;

use serde::{Deserialize, Serialize};

use crate::auth::AuthCommand;
use crate::connection::PortRef;
use crate::id::ElementId;
use crate::interlock::{Interlock, InterlockCommand};
use crate::materials::InventoryCommand;
use crate::production::BatchCommand;
use crate::project::Mode;
use crate::sensor::Alarm;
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
    /// Solo en modo prueba: da por cumplido el paso en curso y sigue por «Sí».
    ForceStep,
    /// Solo en modo prueba: deja el paso en curso y salta al paso `index` de la secuencia.
    SkipToStep {
        index: usize,
    },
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
    Interlock(InterlockCommand),
    /// Problemas de una línea en modo prueba.
    Pipe(crate::piping::PipeCommand),
    /// Disparar o rearmar la protección de un circuito (solo modo prueba).
    Electrical(crate::electrical::ElectricalCommand),
    /// Calibrar: offset y ganancia nuevos; deja el registro en el sensor y un evento.
    Calibrate {
        sensor_id: ElementId,
        offset: f64,
        gain: f64,
    },
    /// Hacer ya el mantenimiento de un plan (orden manual, ADR 0012).
    RunMaintenance {
        plan_id: ElementId,
    },
    /// Empezar o parar la línea de envasado (ADR 0013).
    Packaging(crate::packaging::PackagingCommand),
    /// Pedido de compra a mano (ADR 0014).
    Supply(crate::supply::SupplyCommand),
    /// Pedir un viaje a mano (ADR 0015).
    Transport(crate::transport::TransportCommand),
}

/// Edición del plano. Posiciones y tamaños en mm; se ajustan a la cuadrícula.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EditCommand {
    /// Un equipo nuevo del tipo de catálogo `component_id`.
    /// Coloca un símbolo del banco (`drawing::library`): un equipo o una marca del dibujo.
    PlaceSymbol {
        key: String,
        position: PositionMm,
    },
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
    /// Montar un instrumento en una tubería, a `at_pct` de su largo desde el origen.
    AddSensorOnPipe {
        instrument_id: ElementId,
        connection_id: ElementId,
        at_pct: f64,
    },
    /// Reemplaza todas las alarmas del sensor (ISA-18.2), validadas por campo.
    SetAlarms {
        sensor_id: ElementId,
        alarms: Vec<Alarm>,
    },
    /// Crea (id nuevo) o reemplaza un interbloqueo.
    SetInterlock {
        interlock: Box<Interlock>,
    },
    RemoveInterlock {
        interlock_id: ElementId,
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
    /// Conectar trazando el recorrido con clics: los quiebres van a la especificación nueva.
    ConnectThrough {
        from: PortRef,
        to: PortRef,
        waypoints: Vec<PositionMm>,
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
        sensor: Box<Sensor>,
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
    /// Ancla un equipo a su recipiente (`None`: lo suelta).
    Anchor {
        equipment_id: ElementId,
        host: Option<ElementId>,
    },
    /// DN propio de un puerto (`None`: el de la línea).
    SetPortDn {
        equipment_id: ElementId,
        port_id: String,
        dn: Option<u16>,
    },
    SetConstraints {
        equipment_id: ElementId,
        constraints: Option<Constraints>,
    },
    SetPipeStyle {
        connection_id: ElementId,
        style: PipeStyle,
    },
    /// Especificación de una línea: clase, DN, servicio, recorrido, accesorios…
    SetPipeSpec {
        connection_id: ElementId,
        spec: Box<crate::piping::PipeSpec>,
    },
    /// Crea o reemplaza una clase de material (por id).
    SetMaterialClass {
        class: Box<crate::materials::MaterialClass>,
    },
    RemoveMaterialClass {
        class_id: ElementId,
    },
    /// Pone (o quita, con `None`) la clase de un material.
    AssignMaterialClass {
        material_id: ElementId,
        class_id: Option<ElementId>,
    },
    /// Crea o reemplaza un almacén con sus ubicaciones (por id).
    SetWarehouse {
        warehouse: Box<crate::materials::Warehouse>,
    },
    RemoveWarehouse {
        warehouse_id: ElementId,
    },
    /// Crea o reemplaza un área del plano (por id).
    SetArea {
        area: Box<crate::drawing::Area>,
    },
    /// Quita un área que no contenga otras (sus equipos se quedan donde están).
    RemoveArea {
        area_id: ElementId,
    },
    /// Pone a los equipos del área los tags de su serie y lleva con ellos los de su lazo.
    RenumberArea {
        area_id: ElementId,
    },
    /// Crea o reemplaza una anotación (texto, llamada, cota o nube).
    SetAnnotation {
        annotation: Box<crate::drawing::Annotation>,
    },
    RemoveAnnotation {
        annotation_id: ElementId,
    },
    /// Crea o reemplaza una línea de señal ISA-5.1.
    SetSignal {
        signal: Box<crate::drawing::SignalLine>,
    },
    RemoveSignal {
        signal_id: ElementId,
    },
    /// Hoja, marco, cuadro de rotulación, revisiones y notas.
    SetSheet {
        sheet: Box<crate::drawing::Sheet>,
    },
    /// Pone el equipo en un área a mano (`None`: vuelve a contar su posición).
    AssignArea {
        equipment_id: ElementId,
        area_id: Option<ElementId>,
    },
    /// Acometida eléctrica, alta o cambio.
    SetSupply {
        supply: crate::electrical::Supply,
    },
    /// Tablero eléctrico, alta o cambio.
    SetBoard {
        board: crate::electrical::Board,
    },
    /// Circuito con su protección, maniobra, cable y cargas, alta o cambio.
    SetCircuit {
        circuit: Box<crate::electrical::Circuit>,
    },
    /// Quita una acometida, tablero o circuito que nada más use.
    RemoveElectrical {
        id: ElementId,
    },
    /// Alta o cambio de un experimento (ADR 0007).
    SetExperiment {
        experiment: Box<crate::experiment::Experiment>,
    },
    /// Quita la definición; sus corridas guardadas quedan.
    RemoveExperiment {
        experiment_id: ElementId,
    },
    /// Guarda una corrida con sus réplicas y su resumen.
    RecordExperimentRun {
        run: Box<crate::experiment::ExperimentRun>,
    },
    /// Alta o cambio de una variable con nombre (ADR 0010).
    SetFormula {
        formula: Box<crate::formula::Formula>,
    },
    /// Quita una variable que ninguna otra fórmula usa.
    RemoveFormula {
        formula_id: ElementId,
    },
    /// Alta de una hoja, o cambio de nombre, tamaño o congelado (sus celdas van con
    /// `SetCells`); al renombrar se reescriben las referencias a ella.
    SetSpreadsheet {
        sheet: Box<crate::formula::Spreadsheet>,
    },
    RemoveSpreadsheet {
        sheet_id: ElementId,
    },
    /// Escribe celdas («A1», texto); un texto vacío borra la celda.
    SetCells {
        sheet_id: ElementId,
        cells: Vec<(String, String)>,
    },
    /// Inserta (`count > 0`) o quita filas o columnas desde `at` (desde 0), y reescribe las
    /// referencias del libro.
    ShiftSheet {
        sheet_id: ElementId,
        axis: crate::formula::Axis,
        at: u32,
        count: i64,
    },
    /// La configuración de costos completa (moneda y tarifas; ADR 0011).
    SetCosts {
        costs: Box<crate::cost::CostSettings>,
    },
    /// Fallas, mantenimiento, turnos y ciclos ideales completos (ADR 0012).
    SetManufacturing {
        manufacturing: Box<crate::manufacturing::Manufacturing>,
    },
    /// La línea de envasado completa (ADR 0013).
    SetPackaging {
        packaging: Box<crate::packaging::Packaging>,
    },
    /// Políticas de reposición, términos de proveedores y demanda (ADR 0014).
    SetReplenishment {
        supply: Box<crate::supply::Supply>,
    },
    /// Red, flota, bandas y movimientos (ADR 0015).
    SetTransport {
        transport: Box<crate::transport::Transport>,
    },
    /// Módulos encendidos, ya con sus dependencias (ADR 0016). Apagar no borra datos.
    SetModules {
        modules: crate::modules::ModuleSet,
    },
    /// Las guías de dibujo del plano.
    SetGuides {
        guides: Vec<crate::drawing::Guide>,
    },
    /// Las etapas del proyecto en orden, con sus condiciones (alta, edición, orden y bajas).
    SetStages {
        defs: Vec<crate::stage::StageDef>,
        rules: Vec<crate::stage::StageRule>,
    },
    /// Crea o reemplaza una clase de tubería (por id).
    SetPipeClass {
        class: Box<crate::piping::PipeClass>,
    },
    RemovePipeClass {
        class_id: ElementId,
    },
    /// Parte la línea para insertar un equipo libre (una válvula, un filtro…) entre sus extremos.
    SplitPipe {
        connection_id: ElementId,
        equipment_id: ElementId,
    },
    /// Une la línea `connection_id` con `next`, que sale del equipo al que llega la primera.
    JoinPipes {
        connection_id: ElementId,
        next: ElementId,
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
            Self::Interlock(c) => Some(c.subject()),
            Self::Calibrate { sensor_id, .. } => Some(sensor_id),
            Self::Pipe(c) => Some(c.subject()),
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
            | Self::SetPortDn { equipment_id, .. }
            | Self::Anchor { equipment_id, .. }
            | Self::Duplicate { equipment_id, .. } => Some(equipment_id),
            Self::SetPipeStyle { connection_id, .. }
            | Self::SetPipeSpec { connection_id, .. }
            | Self::SplitPipe { connection_id, .. }
            | Self::JoinPipes { connection_id, .. } => Some(connection_id),
            Self::SetPipeClass { class } => Some(&class.id),
            Self::RemovePipeClass { class_id } => Some(class_id),
            Self::Batch { commands, .. } => commands.first().and_then(Self::subject),
            Self::Restack { .. } => None,
            Self::Connect { from, .. } | Self::ConnectThrough { from, .. } => {
                Some(&from.element_id)
            }
            Self::Disconnect { connection_id } => Some(connection_id),
            Self::SetSequence { sequence } => Some(&sequence.id),
            Self::RemoveSequence { sequence_id } => Some(sequence_id),
            Self::SetSensor { sensor } => Some(&sensor.id),
            Self::SetPower { equipment_id, .. } => Some(equipment_id),
            Self::AddEquipment { .. } | Self::PlaceSymbol { .. } => None,
            Self::SetComponentType { component } => Some(&component.id),
            Self::RemoveComponentType { component_id } => Some(component_id),
            Self::SetInstrumentType { instrument } => Some(&instrument.id),
            Self::RemoveInstrumentType { instrument_id } => Some(instrument_id),
            Self::AddSensor { equipment_id, .. } => Some(equipment_id),
            Self::RemoveSensor { sensor_id } => Some(sensor_id),
            Self::AddSensorOnPipe { connection_id, .. } => Some(connection_id),
            Self::SetAlarms { sensor_id, .. } => Some(sensor_id),
            Self::SetInterlock { interlock } => Some(&interlock.equipment_id),
            Self::RemoveInterlock { interlock_id } => Some(interlock_id),
            Self::SetProjectInfo { .. }
            | Self::SetStages { .. }
            | Self::SetSheet { .. }
            | Self::SetGuides { .. } => None,
            Self::SetSupply { supply } => Some(&supply.id),
            Self::SetBoard { board } => Some(&board.id),
            Self::SetCircuit { circuit } => Some(&circuit.id),
            Self::RemoveElectrical { id } => Some(id),
            Self::SetExperiment { experiment } => Some(&experiment.id),
            Self::RemoveExperiment { experiment_id } => Some(experiment_id),
            Self::RecordExperimentRun { run } => Some(&run.id),
            Self::SetFormula { formula } => Some(&formula.id),
            Self::RemoveFormula { formula_id } => Some(formula_id),
            Self::SetSpreadsheet { sheet } => Some(&sheet.id),
            Self::RemoveSpreadsheet { sheet_id }
            | Self::SetCells { sheet_id, .. }
            | Self::ShiftSheet { sheet_id, .. } => Some(sheet_id),
            Self::SetCosts { .. }
            | Self::SetManufacturing { .. }
            | Self::SetPackaging { .. }
            | Self::SetReplenishment { .. }
            | Self::SetTransport { .. }
            | Self::SetModules { .. } => None,
            Self::SetArea { area } => Some(&area.id),
            Self::AssignArea { equipment_id, .. } => Some(equipment_id),
            Self::RemoveArea { area_id } | Self::RenumberArea { area_id } => Some(area_id),
            Self::SetAnnotation { annotation } => Some(&annotation.id),
            Self::RemoveAnnotation { annotation_id } => Some(annotation_id),
            Self::SetSignal { signal } => Some(&signal.id),
            Self::RemoveSignal { signal_id } => Some(signal_id),
            Self::SetWarehouse { warehouse } => Some(&warehouse.id),
            Self::RemoveWarehouse { warehouse_id } => Some(warehouse_id),
            Self::SetMaterialClass { class } => Some(&class.id),
            Self::RemoveMaterialClass { class_id } => Some(class_id),
            Self::AssignMaterialClass { material_id, .. } => Some(material_id),
        }
    }
}
