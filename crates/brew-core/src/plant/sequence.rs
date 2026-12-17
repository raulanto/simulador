//! Ejecución de secuencias: comandos del operador y avance en cada paso de simulación.

use super::{Change, Plant};
use crate::command::CommandError;
use crate::condition::{Context, check_all};
use crate::equipment::EquipmentState;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::project::Mode;
use crate::sequence::{OnFail, RunStatus, SequenceRun, Step};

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
        self.run = Some(SequenceRun::new(id.clone()));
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

    pub(super) fn continue_sequence(&mut self) -> Result<Change, CommandError> {
        let change = self.shift(
            RunStatus::WaitingOperator,
            RunStatus::Running,
            EventKind::SequenceResumed,
        )?;
        if let Some(run) = &mut self.run {
            run.next_step();
        }
        Ok(change)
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
    fn stop_started(&mut self) {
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

    /// Un paso de simulación de la secuencia en marcha.
    pub(super) fn advance_sequence(&mut self, dt_s: f64) {
        let Some(run) = self.run.clone().filter(|r| r.status == RunStatus::Running) else {
            return;
        };
        let Some(seq) = self.project.sequence(&run.sequence_id).cloned() else {
            return;
        };
        let source = seq.id.clone();
        let Some(step) = seq.steps.get(run.step).cloned() else {
            self.finish(RunStatus::Finished, source, EventKind::SequenceFinished);
            return;
        };
        if !run.entered {
            if let Some(r) = &mut self.run {
                r.entered = true;
            }
            let (index, label) = (run.step, step.label.clone());
            self.emit(
                source.clone(),
                Severity::Info,
                EventKind::StepStarted { index, label },
            );
            if let Err(reason) = self.apply_actions(&step) {
                self.fail_step(&step, source, reason);
                return;
            }
        }
        let elapsed = run.step_elapsed_s + dt_s;
        if let Some(r) = &mut self.run {
            r.step_elapsed_s = elapsed;
        }
        let ctx = Context {
            elapsed_s: elapsed,
            sequence_running: true,
            ..self.context(0.0)
        };
        match check_all(&step.advance, &ctx) {
            Ok(()) => {
                if let Some(r) = &mut self.run {
                    r.next_step();
                }
            }
            Err(reason) if step.timeout_s > 0.0 && elapsed >= step.timeout_s => {
                let reason = format!("«{}» superó {:.0} s: {reason}", step.label, step.timeout_s);
                self.fail_step(&step, source, reason);
            }
            Err(_) => {}
        }
    }

    fn apply_actions(&mut self, step: &Step) -> Result<(), String> {
        for a in &step.actions {
            let to = if a.turn_on {
                EquipmentState::On
            } else {
                EquipmentState::Off
            };
            let current = self.project.equipment(&a.equipment_id).map(|e| e.state);
            // Apagar algo que ya no está encendido (bloqueado, en falla) no es un error del paso.
            let done = current == Some(to)
                || (!a.turn_on && current.is_some_and(|s| s != EquipmentState::On));
            if done {
                continue;
            }
            let (source, kind) = self
                .operate(&a.equipment_id, to)
                .map_err(|e| e.to_string())?;
            self.emit(source, Severity::Info, kind);
            if a.turn_on
                && let Some(r) = &mut self.run
            {
                r.turned_on.push(a.equipment_id.clone());
            }
        }
        Ok(())
    }

    fn fail_step(&mut self, step: &Step, source: ElementId, reason: String) {
        match step.on_fail {
            OnFail::Stop => {
                self.stop_started();
                self.finish(
                    RunStatus::Failed,
                    source,
                    EventKind::SequenceFailed { reason },
                );
            }
            OnFail::Skip => {
                let index = self.run.as_ref().map_or(0, |r| r.step);
                self.emit(
                    source,
                    Severity::Warning,
                    EventKind::StepSkipped { index, reason },
                );
                if let Some(r) = &mut self.run {
                    r.next_step();
                }
            }
            OnFail::AskOperator => {
                if let Some(r) = &mut self.run {
                    r.status = RunStatus::WaitingOperator;
                }
                self.emit(
                    source,
                    Severity::Warning,
                    EventKind::SequenceWaiting { reason },
                );
            }
        }
    }

    fn finish(&mut self, status: RunStatus, source: ElementId, kind: EventKind) {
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
