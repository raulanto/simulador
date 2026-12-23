//! Planta en ejecución: aplica comandos, evalúa alertas, interbloqueos, secuencias y etapas
//! en cada paso, y deja un evento por cada cambio.

mod access;
mod alerts;
mod batch;
mod calibrate;
mod display;
mod editing;
mod electrical;
mod interlocks;
mod inventory;
mod manufacturing;
mod operate;
mod packaging;
mod packaging_goods;
mod packaging_line;
mod piping;
mod safety;
mod sequence;
mod sequence_material;
mod sequence_node;
mod sequence_step;
mod sequence_transport;
mod stage;
mod storage;
mod supply;
mod supply_demand;
mod tick;
mod transport;
mod transport_move;

pub use access::AuthorizationRequest;

#[cfg(test)]
mod access_tests;
#[cfg(test)]
mod arena_tests;
#[cfg(test)]
mod arrange_tests;
#[cfg(test)]
mod balk_tests;
#[cfg(test)]
mod batch_tests;
#[cfg(test)]
mod catalog_tests;
#[cfg(test)]
mod class_tests;
#[cfg(test)]
mod design_tests;
#[cfg(test)]
mod diagnostic_tests;
#[cfg(test)]
mod drawing_tests;
#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod experiment_tests;
#[cfg(test)]
mod formula_tests;
#[cfg(test)]
mod graph_tests;
#[cfg(test)]
mod instrument_tests;
#[cfg(test)]
mod log_window_tests;
#[cfg(test)]
mod lot_rules_tests;
#[cfg(test)]
mod manufacturing_tests;
#[cfg(test)]
mod modules_tests;
#[cfg(test)]
mod packaging_tests;
#[cfg(test)]
mod piping_tests;
#[cfg(test)]
mod queue_tests;
#[cfg(test)]
mod rules_tests;
#[cfg(test)]
mod run_tests;
#[cfg(test)]
mod sequence_tests;
#[cfg(test)]
mod stages_tests;
#[cfg(test)]
mod supply_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transport_step_tests;
#[cfg(test)]
mod transport_tests;
#[cfg(test)]
mod warehouse_tests;

use jiff::Timestamp;

use crate::alert::AlertBook;
use crate::command::{Command, CommandError};
use crate::condition::Context;
use crate::edit::History;
use crate::equipment::EquipmentState;
use crate::error::ProjectError;
use crate::event::{Event, EventKind, Severity, UserId};
use crate::id::ElementId;
use crate::layout::Grid;
use crate::log::{Log, NewEvent};
use crate::project::Project;
use crate::readings::Readings;
use crate::sequence::SequenceRun;
use crate::stage::Stage;

/// Origen de los eventos que no pertenecen a un elemento concreto.
pub const PLANT_SOURCE: &str = "planta";

/// Lo que un comando cambió: origen y tipo del evento que lo cuenta.
type Change = (ElementId, EventKind);

#[derive(Debug, Clone)]
pub struct Plant {
    pub project: Project,
    pub stage: Stage,
    /// Tiempo de simulación en s; lo avanza `tick`.
    pub sim_time_s: f64,
    log: Log,
    history: History,
    readings: Readings,
    /// Estado NE 107 y corriente de cada sensor en la última lectura.
    diagnostics: std::collections::BTreeMap<ElementId, crate::sensor::Diagnosis>,
    /// Lecturas apartadas por no confiables, para mostrarlas.
    unreliable: Readings,
    alerts: AlertBook,
    run: Option<SequenceRun>,
    stage_started_s: f64,
    emergency: bool,
    /// Quién y cuándo, para los eventos que se emiten ahora.
    actor: Option<UserId>,
    wall_time: Timestamp,
    /// Arranques que esperan autorización.
    requests: Vec<AuthorizationRequest>,
    next_request: u32,
    /// Retardo, disparo y enclavamiento de cada interbloqueo.
    interlocks: interlocks::Runtimes,
    piping: piping::Runtime,
    /// Equipos y materiales en el tiempo (ADR 0008).
    stats: crate::stats::PlantStats,
    /// Fallas, mantenimiento, turnos y OEE (ADR 0012).
    mfg: crate::manufacturing::Runtime,
    /// Línea de envasado en marcha (ADR 0013).
    pack: crate::packaging::LineRun,
    supply: crate::supply::SupplyRun,
    transport: crate::transport::TransportRun,
}

impl Plant {
    /// Valida el proyecto y deja el evento de carga en la bitácora.
    pub fn new(project: Project, wall_time: Timestamp) -> Result<Self, ProjectError> {
        project.validate()?;
        let name = project.name.clone();
        let mut plant = Self {
            stage: project.first_stage(),
            sim_time_s: 0.0,
            log: Log::default(),
            history: History::default(),
            readings: Readings::new(),
            diagnostics: Default::default(),
            unreliable: Readings::new(),
            alerts: AlertBook::default(),
            run: None,
            stage_started_s: 0.0,
            emergency: false,
            actor: None,
            wall_time,
            requests: Vec::new(),
            next_request: 0,
            interlocks: Default::default(),
            piping: Default::default(),
            stats: Default::default(),
            mfg: Default::default(),
            pack: Default::default(),
            supply: Default::default(),
            transport: Default::default(),
            project,
        };
        plant.emit(
            ElementId::new(PLANT_SOURCE),
            Severity::Info,
            EventKind::ProjectLoaded { name },
        );
        Ok(plant)
    }

    pub fn log(&self) -> &Log {
        &self.log
    }

    /// Olvida de la memoria los eventos anteriores a `saved` (los que ya guardó quien llama),
    /// dejando los `keep` más nuevos. Los de un lote abierto se quedan: sus KPIs se calculan con
    /// ellos hasta que se cierra. Devuelve cuántos olvidó.
    pub fn trim_log(&mut self, saved: u64, keep: usize) -> usize {
        let open = self
            .project
            .batches
            .iter()
            .filter(|b| b.status == crate::production::BatchStatus::Open)
            .map(|b| b.first_event)
            .min()
            .unwrap_or(u64::MAX);
        self.log.forget_before(saved.min(open), keep)
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn readings(&self) -> &Readings {
        &self.readings
    }

    /// Diagnóstico del sensor en la última lectura (OK si todavía no leyó).
    pub fn diagnosis(&self, id: &ElementId) -> crate::sensor::Diagnosis {
        self.diagnostics.get(id).copied().unwrap_or_default()
    }

    pub fn alerts(&self) -> &AlertBook {
        &self.alerts
    }

    pub fn run(&self) -> Option<&SequenceRun> {
        self.run.as_ref()
    }

    pub fn stats(&self) -> &crate::stats::PlantStats {
        &self.stats
    }

    /// Borra lo medido (fin del calentamiento de un experimento); la planta sigue igual.
    pub fn reset_stats(&mut self) {
        self.stats.reset();
        self.mfg.reset(self.sim_time_s);
        self.supply.reset();
        self.transport.reset(self.sim_time_s);
        if let Some(r) = &mut self.run {
            r.reset_stats();
        }
    }

    pub fn emergency(&self) -> bool {
        self.emergency
    }

    /// Segundos en la etapa actual.
    pub fn stage_elapsed_s(&self) -> f64 {
        self.sim_time_s - self.stage_started_s
    }

    /// Valida y aplica un comando. Un rechazo también queda en la bitácora.
    pub fn execute(
        &mut self,
        command: Command,
        user: UserId,
        wall_time: Timestamp,
    ) -> Result<&Event, CommandError> {
        self.actor = Some(user.clone());
        self.wall_time = wall_time;
        if let Err(err) = self.check_permission(&command, &user) {
            self.reject(&command, &err);
            return Err(err);
        }
        let result = match &command {
            Command::TurnOn { equipment_id } => self.turn_on(equipment_id),
            Command::TurnOff { equipment_id } => {
                // Apagar lo que esperaba autorización retira la solicitud.
                self.requests.retain(|r| &r.equipment_id != equipment_id);
                self.operate(equipment_id, EquipmentState::Off)
            }
            Command::Edit(edit) => self.edit(edit),
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
            Command::AcknowledgeAlert { alert_id } => self.acknowledge(alert_id),
            Command::ForceStage { stage } => self.force_stage(*stage),
            Command::StartSequence { sequence_id } => self.start_sequence(sequence_id),
            Command::PauseSequence => self.pause_sequence(),
            Command::ResumeSequence => self.resume_sequence(),
            Command::ContinueSequence => self.continue_sequence(),
            Command::ForceStep => self.skip_step(None),
            Command::SkipToStep { index } => self.skip_step(Some(*index)),
            Command::AbortSequence => self.abort_sequence("a pedido del operador"),
            Command::EmergencyStop => Ok(self.emergency_stop()),
            Command::ResetEmergency => self.reset_emergency(),
            Command::InjectFault { equipment_id } => self.inject_fault(equipment_id),
            Command::SetSensorFault { sensor_id, fault } => {
                self.set_sensor_fault(sensor_id, *fault)
            }
            Command::ResetFault { equipment_id } => self.reset_fault(equipment_id),
            Command::SetMode { mode } => self.set_mode(*mode),
            Command::ResetSimulation => Ok(self.reset_simulation()),
            Command::Inventory(c) => self.inventory(c),
            Command::Batch(c) => self.batch(c),
            Command::Auth(c) => self.access(c),
            Command::Interlock(c) => self.interlock_command(c),
            Command::Pipe(c) => self.pipe_command(c),
            Command::Electrical(c) => self.electrical_command(c),
            Command::Calibrate {
                sensor_id,
                offset,
                gain,
            } => self.calibrate(sensor_id, *offset, *gain),
            Command::RunMaintenance { plan_id } => self.run_plan_now(plan_id),
            Command::Packaging(c) => self.packaging_command(c),
            Command::Supply(c) => self.supply_command(c),
            Command::Transport(c) => self.transport_command(c),
        };
        match result {
            Ok((source, kind)) => {
                let severity = severity_of(&kind);
                let seq = self.emit(source, severity, kind).seq;
                if let Command::ForceStage { stage } = command {
                    self.entered(stage);
                }
                // Recién emitido: nada olvida eventos dentro de `execute`.
                Ok(&self.log.since(seq)[0])
            }
            Err(err) => {
                self.reject(&command, &err);
                Err(err)
            }
        }
    }

    /// Con qué se evalúan condiciones ahora.
    fn context(&self, elapsed_s: f64) -> Context<'_> {
        Context {
            project: &self.project,
            readings: &self.readings,
            elapsed_s,
            sequence_running: self.run.as_ref().is_some_and(|r| !r.status.is_over()),
            plant: Some(self),
        }
    }

    /// El rechazo va a la bitácora del elemento si existe, o a la de la planta.
    fn reject(&mut self, command: &Command, err: &CommandError) {
        let known = |id: &&ElementId| {
            self.project.equipment(id).is_some()
                || self.project.sensor(id).is_some()
                || self.project.sequence(id).is_some()
                || self.project.connections.iter().any(|c| &c.id == *id)
        };
        let source = command
            .subject()
            .filter(known)
            .cloned()
            .unwrap_or_else(|| ElementId::new(PLANT_SOURCE));
        let reason = err.to_string();
        self.emit(
            source,
            Severity::Warning,
            EventKind::CommandRejected { reason },
        );
    }

    fn emit(&mut self, source_id: ElementId, severity: Severity, kind: EventKind) -> &Event {
        self.log.push(NewEvent {
            source_id,
            user_id: self.actor.clone(),
            sim_time_s: self.sim_time_s,
            wall_time: self.wall_time,
            severity,
            kind,
        })
    }
}

fn severity_of(kind: &EventKind) -> Severity {
    match kind {
        EventKind::EmergencyStop | EventKind::CircuitTripped { .. } => Severity::Critical,
        EventKind::FaultInjected
        | EventKind::SequenceFailed { .. }
        | EventKind::SequenceAborted { .. }
        | EventKind::SequenceWaiting { .. }
        | EventKind::StepBranched { .. }
        | EventKind::StepRetried { .. } => Severity::Warning,
        _ => Severity::Info,
    }
}

impl Plant {
    /// Ajuste de posiciones y tamaños del plano, según la configuración del proyecto.
    pub fn grid(&self) -> Grid {
        self.project.settings.grid()
    }
}
