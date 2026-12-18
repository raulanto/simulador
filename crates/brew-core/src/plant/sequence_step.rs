//! Avance de la secuencia en marcha por su grafo: entrar al paso, aplicar sus acciones,
//! esperar su condición y salir por «Sí» o, si falla, por lo que diga `on_fail`.

use super::Plant;
use crate::condition::{Context, check_all};
use crate::equipment::EquipmentState;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::sequence::{OnFail, RunStatus, Sequence, Step, StepKind};

impl Plant {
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
                self.fail_step(&seq, &step, source, reason);
                return;
            }
            if step.kind == StepKind::Authorization {
                if let Some(r) = &mut self.run {
                    r.status = RunStatus::WaitingAuthorization;
                }
                let reason = format!("«{}» espera la autorización de un supervisor", step.label);
                self.emit(
                    source,
                    Severity::Warning,
                    EventKind::SequenceWaiting { reason },
                );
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
        let result = check_all(&step.advance, &ctx);
        match (step.kind, result) {
            (_, Ok(())) => self.jump_next(),
            // Una decisión no espera: lo que no se cumple sale por «No».
            (StepKind::Decision, Err(reason)) => {
                let to = seq.fail_index(run.step);
                self.branch(&seq, source, reason, to, false);
            }
            (_, Err(reason)) if step.timeout_s > 0.0 && elapsed >= step.timeout_s => {
                let reason = format!("«{}» superó {:.0} s: {reason}", step.label, step.timeout_s);
                self.fail_step(&seq, &step, source, reason);
            }
            (_, Err(_)) => {}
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

    /// Sale del paso actual hacia `to` (o al fin) y lo deja anotado.
    /// `skipped`: salta por «Sí» (`OnFail::Skip`); si no, sale por «No».
    fn branch(
        &mut self,
        seq: &Sequence,
        source: ElementId,
        reason: String,
        to: Option<usize>,
        skipped: bool,
    ) {
        let index = self.run.as_ref().map_or(0, |r| r.step);
        let target = to
            .and_then(|i| seq.steps.get(i))
            .map_or("fin".into(), |s| format!("«{}»", s.label));
        let reason = format!("{reason} → {target}");
        let kind = if skipped {
            EventKind::StepSkipped { index, reason }
        } else {
            EventKind::StepBranched { index, reason }
        };
        self.emit(source, Severity::Warning, kind);
        if let Some(r) = &mut self.run {
            r.jump(to);
        }
    }

    fn fail_step(&mut self, seq: &Sequence, step: &Step, source: ElementId, reason: String) {
        let index = self.run.as_ref().map_or(0, |r| r.step);
        let attempts = self.run.as_ref().map_or(0, |r| r.attempts);
        match step.on_fail {
            OnFail::Retry if attempts < step.retries => {
                if let Some(r) = &mut self.run {
                    r.attempts += 1;
                    r.restart();
                }
                let attempt = attempts + 1;
                self.emit(
                    source,
                    Severity::Warning,
                    EventKind::StepRetried {
                        index,
                        attempt,
                        reason,
                    },
                );
            }
            OnFail::Stop | OnFail::Retry => {
                self.stop_started();
                if let Some(r) = &mut self.run {
                    r.failed = Some(index);
                }
                self.finish(
                    RunStatus::Failed,
                    source,
                    EventKind::SequenceFailed { reason },
                );
            }
            OnFail::Skip => {
                let to = seq.next_index(index);
                self.branch(seq, source, reason, to, true);
            }
            OnFail::Goto => {
                let to = seq.fail_index(index);
                self.branch(seq, source, reason, to, false);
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
}
