//! Planta en ejecución: aplica comandos sobre el proyecto y emite eventos.

use jiff::Timestamp;

use crate::command::{Command, CommandError};
use crate::equipment::EquipmentState;
use crate::error::ProjectError;
use crate::event::{Event, EventKind, Severity, UserId};
use crate::id::ElementId;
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
    log: Log,
}

impl Plant {
    /// Valida el proyecto y deja el evento de carga en la bitácora.
    pub fn new(project: Project, wall_time: Timestamp) -> Result<Self, ProjectError> {
        project.validate()?;
        let name = project.name.clone();
        let mut plant = Self {
            stage: Stage::E0Preparation,
            sim_time_s: 0.0,
            log: Log::default(),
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

    /// Valida y aplica un comando. Un rechazo también queda en la bitácora.
    pub fn execute(
        &mut self,
        command: Command,
        user: UserId,
        wall_time: Timestamp,
    ) -> Result<&Event, CommandError> {
        let (id, target) = command.target();
        let id = id.clone();
        match self.check(&id, target) {
            Ok(from) => {
                if let Some(eq) = self.project.equipment_mut(&id) {
                    eq.state = target;
                }
                let kind = EventKind::EquipmentStateChanged { from, to: target };
                Ok(self.emit(id, Some(user), wall_time, Severity::Info, kind))
            }
            Err(err) => {
                let source = match err {
                    CommandError::UnknownEquipment(_) => ElementId::new(PLANT_SOURCE),
                    CommandError::InvalidTransition { .. } => id,
                };
                let reason = err.to_string();
                self.emit(
                    source,
                    Some(user),
                    wall_time,
                    Severity::Warning,
                    EventKind::CommandRejected { reason },
                );
                Err(err)
            }
        }
    }

    /// Devuelve el estado actual si el cambio está permitido.
    fn check(
        &self,
        id: &ElementId,
        target: EquipmentState,
    ) -> Result<EquipmentState, CommandError> {
        let eq = self
            .project
            .equipment(id)
            .ok_or_else(|| CommandError::UnknownEquipment(id.clone()))?;
        if eq.state.can_go_to(target) {
            Ok(eq.state)
        } else {
            Err(CommandError::InvalidTransition {
                id: id.clone(),
                from: eq.state.label(),
                to: target.label(),
            })
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::EquipmentKind;
    use crate::test_support::equipment;

    fn plant() -> Plant {
        let pump = |id, state| equipment(id, EquipmentKind::Pump, state, vec![]);
        let mut p = Project::new("prueba");
        p.equipment.push(pump("p-101", EquipmentState::Off));
        p.equipment.push(pump("p-102", EquipmentState::Fault));
        match Plant::new(p, Timestamp::UNIX_EPOCH) {
            Ok(plant) => plant,
            Err(e) => panic!("proyecto inválido: {e}"),
        }
    }

    fn user() -> UserId {
        UserId("operador".into())
    }

    fn turn_on(id: &str) -> Command {
        Command::TurnOn {
            equipment_id: ElementId::new(id),
        }
    }

    #[test]
    fn new_plant_starts_at_e0_with_load_event() {
        let plant = plant();
        assert_eq!(plant.stage, Stage::E0Preparation);
        assert_eq!(plant.log().all().len(), 1);
        assert!(matches!(
            plant.log().all()[0].kind,
            EventKind::ProjectLoaded { .. }
        ));
    }

    #[test]
    fn turn_on_changes_state_and_emits_event_with_user() {
        let mut plant = plant();
        let id = ElementId::new("p-101");
        let event = match plant.execute(turn_on("p-101"), user(), Timestamp::UNIX_EPOCH) {
            Ok(e) => e.clone(),
            Err(e) => panic!("rechazado: {e}"),
        };
        assert_eq!(event.source_id, id);
        assert_eq!(event.user_id, Some(user()));
        assert_eq!(event.severity, Severity::Info);
        assert_eq!(
            plant.project.equipment(&id).map(|e| e.state),
            Some(EquipmentState::On)
        );
    }

    #[test]
    fn faulted_equipment_cannot_turn_on_and_rejection_is_logged() {
        let mut plant = plant();
        let id = ElementId::new("p-102");
        let err = plant.execute(turn_on("p-102"), user(), Timestamp::UNIX_EPOCH);
        assert!(matches!(err, Err(CommandError::InvalidTransition { .. })));
        assert_eq!(
            plant.project.equipment(&id).map(|e| e.state),
            Some(EquipmentState::Fault)
        );
        let logged: Vec<_> = plant.log().for_source(&id).collect();
        assert_eq!(logged.len(), 1);
        assert_eq!(logged[0].severity, Severity::Warning);
    }

    #[test]
    fn unknown_equipment_is_rejected() {
        let mut plant = plant();
        assert!(matches!(
            plant.execute(turn_on("nada"), user(), Timestamp::UNIX_EPOCH),
            Err(CommandError::UnknownEquipment(_))
        ));
    }

    #[test]
    fn element_log_is_general_log_filtered_by_source() {
        let mut plant = plant();
        let a = ElementId::new("p-101");
        let off = Command::TurnOff {
            equipment_id: a.clone(),
        };
        let _ = plant.execute(turn_on("p-101"), user(), Timestamp::UNIX_EPOCH);
        let _ = plant.execute(turn_on("p-102"), user(), Timestamp::UNIX_EPOCH);
        let _ = plant.execute(off, user(), Timestamp::UNIX_EPOCH);
        let seqs: Vec<u64> = plant.log().all().iter().map(|e| e.seq).collect();
        assert_eq!(seqs, vec![0, 1, 2, 3]);
        let mine: Vec<u64> = plant.log().for_source(&a).map(|e| e.seq).collect();
        assert_eq!(mine, vec![1, 3]);
        assert_eq!(plant.log().at_least(Severity::Warning).count(), 1);
    }
}
