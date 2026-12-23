//! Avance de la secuencia en marcha por su grafo. Cada entidad entra a su nodo (lo que hace al
//! entrar está en `sequence_node.rs`), espera su condición, su tiempo o su turno en el recurso,
//! y sale por «Sí» o, si falla, por lo que diga `on_fail`. La entidad de referencia vive en los
//! campos de `SequenceRun`; las demás se cambian por ella el tiempo que se procesan.

use super::Plant;
use crate::condition::{Context, check_all};
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::sequence::{OnFail, RunStatus, Sequence, Step, StepKind};

/// Lo que decide un nodo al entrar.
pub(super) enum Entry {
    /// Se queda: espera su condición, su tiempo o su turno.
    Stay,
    /// Sale por «Sí» ya.
    Next,
    /// Sale hacia este nodo (o al fin), anotándolo como rama «No».
    Branch(Option<usize>, String),
    Fail(String),
    /// Toda la secuencia espera (operador o autorización).
    Wait(RunStatus, String),
    /// El nodo ya movió la entidad (llamada a un predefinido, salida).
    Moved,
}

impl Plant {
    /// Un paso de simulación de la secuencia en marcha.
    pub(super) fn advance_sequence(&mut self, dt_s: f64) {
        if !self
            .run
            .as_ref()
            .is_some_and(|r| r.status == RunStatus::Running)
        {
            return;
        }
        self.arrive(dt_s);
        self.advance_token(dt_s, false);
        let mut k = 0;
        while self.run.as_ref().is_some_and(|r| k < r.others.len()) {
            if let Some(r) = &mut self.run {
                r.swap(k);
            }
            self.advance_token(dt_s, true);
            let waiting = self
                .run
                .as_ref()
                .is_some_and(|r| r.status != RunStatus::Running);
            // Si esta entidad hace esperar a la secuencia, se queda como la de referencia:
            // «Continuar» actúa sobre ella.
            if waiting {
                return;
            }
            if let Some(r) = &mut self.run {
                r.swap(k);
            }
            k += 1;
        }
        self.account(dt_s);
        self.reap();
    }

    /// Tiempo en marcha, para la utilización (el recurso ocupado se suma al avanzar).
    fn account(&mut self, dt_s: f64) {
        if let Some(r) = &mut self.run {
            r.sample(dt_s);
            r.time_s += dt_s;
        }
    }

    /// Quita las entidades que salieron y termina cuando no queda ninguna ni por llegar.
    fn reap(&mut self) {
        let Some(r) = &mut self.run else { return };
        r.others.retain(|t| t.step != usize::MAX);
        if r.step != usize::MAX || r.status != RunStatus::Running {
            return;
        }
        if !r.others.is_empty() {
            r.swap(0);
            r.others.remove(0);
            return;
        }
        if r.arrivals.iter().any(|a| a.left > 0) {
            return;
        }
        if let Some((seq, _, back, done)) = r.stack.pop() {
            r.arrivals.clear();
            // Fin de un proceso predefinido: vuelve a donde se llamó.
            r.sequence_id = seq;
            r.done = done;
            r.step = back.unwrap_or(usize::MAX);
            r.restart();
            return self.reap();
        }
        let source = r.sequence_id.clone();
        self.finish(RunStatus::Finished, source, EventKind::SequenceFinished);
    }

    /// La entidad de referencia en su nodo; `quiet` para las demás (no llenan la bitácora).
    fn advance_token(&mut self, dt_s: f64, quiet: bool) {
        let Some(run) = self.run.clone() else { return };
        let Some(seq) = self.project.sequence(&run.sequence_id).cloned() else {
            return;
        };
        let source = seq.id.clone();
        let i = run.step;
        let Some(step) = seq.steps.get(i).cloned() else {
            return;
        };
        if !run.entered {
            if let Some(r) = &mut self.run {
                r.entered = true;
                r.stat(i).entered += 1;
            }
            if !quiet {
                let label = step.label.clone();
                self.emit(
                    source.clone(),
                    Severity::Info,
                    EventKind::StepStarted { index: i, label },
                );
            }
            match self.enter(&seq, i, &step) {
                Entry::Stay => {}
                Entry::Next => return self.jump_next(),
                Entry::Moved => return,
                Entry::Branch(to, reason) => return self.branch(&seq, source, reason, to, false),
                Entry::Fail(reason) => return self.fail_step(&seq, &step, source, reason),
                Entry::Wait(status, reason) => {
                    if let Some(r) = &mut self.run {
                        r.status = status;
                    }
                    self.emit(
                        source,
                        Severity::Warning,
                        EventKind::SequenceWaiting { reason },
                    );
                    return;
                }
            }
        }
        if !self.ready(&seq, i, &step) {
            if let Some(r) = &mut self.run {
                let e = &mut r.entity;
                e.queue_here_s += dt_s;
                e.queue_s += dt_s;
                e.by_class[crate::sequence::ValueClass::Wait.index()] += dt_s;
            }
            if step.kind == StepKind::Module {
                self.renege(&seq, i);
            }
            return;
        }
        let elapsed = run.step_elapsed_s + dt_s;
        if let Some(r) = &mut self.run {
            r.step_elapsed_s = elapsed;
            r.entity.by_class[step.value_class().index()] += dt_s;
            if r.entity.seized {
                r.stat(i).busy_s += dt_s;
            }
        }
        let ctx = Context {
            elapsed_s: elapsed,
            sequence_running: true,
            ..self.context(0.0)
        };
        let delay = self.run.as_ref().map_or(0.0, |r| r.entity.delay_s);
        let result = check_all(&step.advance, &ctx)
            .and_then(|()| {
                (elapsed >= delay)
                    .then_some(())
                    .ok_or_else(|| format!("faltan {:.0} s", delay - elapsed))
            })
            .and_then(|()| match step.kind {
                StepKind::Transport => self.trip_arrived(),
                _ => Ok(()),
            });
        match (step.kind, result) {
            (_, Ok(())) => {
                self.leave(&step, i);
                self.jump_next()
            }
            // Una decisión no espera: lo que no se cumple sale por «No».
            (StepKind::Decision | StepKind::Decide, Err(reason)) => {
                let to = seq.fail_index(i);
                self.branch(&seq, source, reason, to, false);
            }
            (_, Err(reason)) if step.timeout_s > 0.0 && elapsed >= step.timeout_s => {
                let reason = format!("«{}» superó {:.0} s: {reason}", step.label, step.timeout_s);
                self.leave(&step, i);
                self.fail_step(&seq, &step, source, reason);
            }
            (_, Err(_)) => {}
        }
    }

    /// Sale del paso actual hacia `to` (o al fin) y lo deja anotado.
    /// `skipped`: salta por «Sí» (`OnFail::Skip`); si no, sale por «No».
    pub(super) fn branch(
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
                let kind = EventKind::StepRetried {
                    index,
                    attempt,
                    reason,
                };
                self.emit(source, Severity::Warning, kind);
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
