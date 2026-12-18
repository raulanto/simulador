//! Etapas: avance automático por condiciones y forzado por el operador.

use super::{Change, PLANT_SOURCE, Plant};
use crate::condition::{check_all, count_met};
use crate::event::EventKind;
use crate::id::ElementId;
use crate::stage::{Stage, StageRule};

impl Plant {
    fn rule(&self, stage: Stage) -> Option<&StageRule> {
        self.project.stages.iter().find(|r| r.stage == stage)
    }

    /// Condiciones de salida de la etapa actual que se cumplen, de cuántas.
    pub fn stage_progress(&self) -> (usize, usize) {
        let ctx = self.context(self.stage_elapsed_s());
        self.rule(self.stage)
            .map_or((0, 0), |r| count_met(&r.exit, &ctx))
    }

    /// Por qué la etapa actual aún no avanza, si tiene regla.
    pub fn stage_blocker(&self) -> Option<String> {
        let ctx = self.context(self.stage_elapsed_s());
        let rule = self.rule(self.stage)?;
        check_all(&rule.exit, &ctx)
            .err()
            .or_else(|| self.stage.next().and_then(|n| self.materials_blocker(n)))
    }

    pub(super) fn change_stage(&mut self, to: Stage, forced: bool) -> Change {
        let from = self.stage;
        self.stage = to;
        self.stage_started_s = self.sim_time_s;
        (
            ElementId::new(PLANT_SOURCE),
            EventKind::StageChanged { from, to, forced },
        )
    }

    /// Pasa a la siguiente si se cumple la salida de esta y la entrada de la siguiente.
    pub(super) fn advance_stage(&mut self) {
        let Some(next) = self.stage.next() else {
            return;
        };
        let Some(rule) = self.rule(self.stage).filter(|r| !r.exit.is_empty()) else {
            return;
        };
        let ctx = self.context(self.stage_elapsed_s());
        let exit_ok = check_all(&rule.exit, &ctx).is_ok();
        let entry_ok = self
            .rule(next)
            .is_none_or(|r| check_all(&r.entry, &ctx).is_ok());
        if exit_ok && entry_ok && self.materials_blocker(next).is_none() {
            let (source, kind) = self.change_stage(next, false);
            self.emit(source, crate::event::Severity::Info, kind);
            self.consume_for(next);
        }
    }
}
