//! Ejecución de secuencias: comandos del operador y avance en cada paso de simulación.

use super::{Change, Plant};
use crate::command::CommandError;
use crate::equipment::EquipmentState;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::project::Mode;
use crate::sequence::{RunStatus, SequenceRun};

impl Plant {
    pub(super) fn start_sequence(&mut self, id: &ElementId) -> Result<Change, CommandError> {
        if self.project.mode == Mode::Real {
            return Err(CommandError::RealMode);
        }
        if self.emergency {
            return Err(CommandError::EmergencyActive);
        }
        if self.run.as_ref().is_some_and(|r| !r.status.is_over()) {
            return Err(CommandError::SequenceBusy);
        }
        let name = self
            .project
            .sequence(id)
            .map(|s| s.name.clone())
            .ok_or_else(|| CommandError::UnknownSequence(id.clone()))?;
        let start = self
            .project
            .sequence(id)
            .and_then(|s| s.start_index())
            .unwrap_or(usize::MAX);
        self.run = Some(SequenceRun::new(
            id.clone(),
            start,
            self.project.settings.simulation.seed,
        ));
        Ok((id.clone(), EventKind::SequenceStarted { name }))
    }

    /// Cambia el estado de la ejecución si está en `from`.
    fn shift(
        &mut self,
        from: RunStatus,
        to: RunStatus,
        kind: EventKind,
    ) -> Result<Change, CommandError> {
        match &mut self.run {
            Some(run) if run.status == from => {
                run.status = to;
                Ok((run.sequence_id.clone(), kind))
            }
            _ => Err(CommandError::SequenceNotIn(from.label())),
        }
    }

    pub(super) fn pause_sequence(&mut self) -> Result<Change, CommandError> {
        self.shift(
            RunStatus::Running,
            RunStatus::Paused,
            EventKind::SequencePaused,
        )
    }

    pub(super) fn resume_sequence(&mut self) -> Result<Change, CommandError> {
        self.shift(
            RunStatus::Paused,
            RunStatus::Running,
            EventKind::SequenceResumed,
        )
    }

    /// Sigue por «Sí» desde un paso que esperaba al operador o una autorización.
    pub(super) fn continue_sequence(&mut self) -> Result<Change, CommandError> {
        let waiting = self.run.as_ref().map(|r| r.status);
        let from = match waiting {
            Some(RunStatus::WaitingAuthorization) => RunStatus::WaitingAuthorization,
            _ => RunStatus::WaitingOperator,
        };
        let change = self.shift(from, RunStatus::Running, EventKind::SequenceResumed)?;
        self.jump_next();
        Ok(change)
    }

    /// Forzar el paso en curso (`None`: sigue por «Sí») o saltar a otro; solo en modo prueba,
    /// en marcha o en pausa (no salta una espera de autorización ni del operador).
    pub(super) fn skip_step(&mut self, target: Option<usize>) -> Result<Change, CommandError> {
        if self.project.mode == Mode::Real {
            return Err(CommandError::RealMode);
        }
        let Some(run) = self
            .run
            .clone()
            .filter(|r| matches!(r.status, RunStatus::Running | RunStatus::Paused))
        else {
            return Err(CommandError::SequenceNotIn(RunStatus::Running.label()));
        };
        let seq = self
            .project
            .sequence(&run.sequence_id)
            .cloned()
            .ok_or_else(|| CommandError::UnknownSequence(run.sequence_id.clone()))?;
        let index = run.step;
        let step = seq
            .steps
            .get(index)
            .cloned()
            .ok_or_else(|| CommandError::InvalidParameter("no hay un paso en curso".into()))?;
        let to = match target {
            None => seq.next_index(index),
            Some(i) if i < seq.steps.len() => Some(i),
            Some(i) => {
                return Err(CommandError::InvalidParameter(format!(
                    "la secuencia no tiene el paso {}",
                    i + 1
                )));
            }
        };
        let goes = to
            .and_then(|i| seq.steps.get(i))
            .map_or("fin".into(), |s| format!("«{}»", s.label));
        let reason = match target {
            None => format!("«{}» forzado por el operador → {goes}", step.label),
            Some(_) => format!("salto pedido por el operador → {goes}"),
        };
        self.leave(&step, index);
        if let Some(r) = &mut self.run {
            r.jump(to);
        }
        Ok((seq.id, EventKind::StepSkipped { index, reason }))
    }

    /// Pasa al paso que sigue por «Sí» al actual.
    pub(super) fn jump_next(&mut self) {
        let Some(run) = &self.run else { return };
        let to = self
            .project
            .sequence(&run.sequence_id)
            .and_then(|s| s.next_index(run.step));
        if let Some(r) = &mut self.run {
            r.jump(to);
        }
    }

    pub(super) fn abort_sequence(&mut self, reason: &str) -> Result<Change, CommandError> {
        let Some(run) = self.run.as_mut().filter(|r| !r.status.is_over()) else {
            return Err(CommandError::SequenceNotIn(RunStatus::Running.label()));
        };
        run.status = RunStatus::Aborted;
        let id = run.sequence_id.clone();
        self.stop_started();
        let reason = reason.to_string();
        Ok((id, EventKind::SequenceAborted { reason }))
    }

    /// Apaga lo que encendió la secuencia y sigue encendido.
    pub(super) fn stop_started(&mut self) {
        let ids = self.run.as_mut().map(|r| std::mem::take(&mut r.turned_on));
        for id in ids.unwrap_or_default() {
            if self
                .project
                .equipment(&id)
                .is_some_and(|e| e.state == EquipmentState::On)
            {
                self.set_state(&id, EquipmentState::Off);
                let (from, to) = (EquipmentState::On, EquipmentState::Off);
                self.emit(
                    id,
                    Severity::Info,
                    EventKind::EquipmentStateChanged { from, to },
                );
            }
        }
    }

    pub(super) fn finish(&mut self, status: RunStatus, source: ElementId, kind: EventKind) {
        if let Some(r) = &mut self.run {
            r.status = status;
        }
        let severity = if status == RunStatus::Finished {
            Severity::Info
        } else {
            Severity::Warning
        };
        self.emit(source, severity, kind);
    }
}
