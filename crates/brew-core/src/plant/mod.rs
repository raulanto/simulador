//! Planta en ejecución: aplica comandos sobre el proyecto y emite eventos.

mod editing;
mod operate;

#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod tests;

use jiff::Timestamp;

use crate::command::{Command, CommandError};
use crate::edit::History;
use crate::equipment::EquipmentState;
use crate::error::ProjectError;
use crate::event::{Event, EventKind, Severity, UserId};
use crate::id::ElementId;
use crate::layout::Grid;
use crate::log::{Log, NewEvent};
use crate::project::Project;
use crate::stage::Stage;

/// Origen de los eventos que no pertenecen a un elemento concreto.
pub const PLANT_SOURCE: &str = "planta";

#[derive(Debug, Clone)]
pub struct Plant {
    pub project: Project,
    pub stage: Stage,
    /// Tiempo de simulación en s; lo avanza el motor.
    pub sim_time_s: f64,
    /// Ajuste de posiciones y tamaños del plano.
    pub grid: Grid,
    log: Log,
    history: History,
}

/// Quién y cuándo, para cada evento que deja un comando.
struct Origin {
    user: UserId,
    wall_time: Timestamp,
}

impl Plant {
    /// Valida el proyecto y deja el evento de carga en la bitácora.
    pub fn new(project: Project, wall_time: Timestamp) -> Result<Self, ProjectError> {
        project.validate()?;
        let name = project.name.clone();
        let mut plant = Self {
            stage: Stage::E0Preparation,
            sim_time_s: 0.0,
            grid: Grid::default(),
            log: Log::default(),
            history: History::default(),
            project,
        };
        plant.emit(
            ElementId::new(PLANT_SOURCE),
            None,
            wall_time,
            Severity::Info,
            EventKind::ProjectLoaded { name },
        );
        Ok(plant)
    }

    pub fn log(&self) -> &Log {
        &self.log
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    /// Valida y aplica un comando. Un rechazo también queda en la bitácora.
    pub fn execute(
        &mut self,
        command: Command,
        user: UserId,
        wall_time: Timestamp,
    ) -> Result<&Event, CommandError> {
        let origin = Origin { user, wall_time };
        let result = match &command {
            Command::TurnOn { equipment_id } => self.operate(equipment_id, EquipmentState::On),
            Command::TurnOff { equipment_id } => self.operate(equipment_id, EquipmentState::Off),
            Command::Edit(edit) => self.edit(edit),
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
        };
        match result {
            Ok((source, kind)) => Ok(self.emit(
                source,
                Some(origin.user),
                origin.wall_time,
                Severity::Info,
                kind,
            )),
            Err(err) => {
                self.reject(&command, &err, origin);
                Err(err)
            }
        }
    }

    /// El rechazo va a la bitácora del elemento si existe, o a la de la planta.
    fn reject(&mut self, command: &Command, err: &CommandError, origin: Origin) {
        let known = |id: &&ElementId| {
            self.project.equipment(id).is_some()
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
            Some(origin.user),
            origin.wall_time,
            Severity::Warning,
            EventKind::CommandRejected { reason },
        );
    }

    fn emit(
        &mut self,
        source_id: ElementId,
        user_id: Option<UserId>,
        wall_time: Timestamp,
        severity: Severity,
        kind: EventKind,
    ) -> &Event {
        self.log.push(NewEvent {
            source_id,
            user_id,
            sim_time_s: self.sim_time_s,
            wall_time,
            severity,
            kind,
        })
    }
}
