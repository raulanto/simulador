//! Edición del plano con deshacer y rehacer.

use super::Plant;
use crate::command::{CommandError, EditCommand};
use crate::edit::plan;
use crate::event::EventKind;
use crate::id::ElementId;

impl Plant {
    /// El plano no se edita con una secuencia en marcha: cambiaría lo que está operando.
    fn ensure_idle(&self) -> Result<(), CommandError> {
        match &self.run {
            Some(r) if !r.status.is_over() => Err(CommandError::SequenceBusy),
            _ => Ok(()),
        }
    }

    pub(super) fn edit(
        &mut self,
        command: &EditCommand,
    ) -> Result<(ElementId, EventKind), CommandError> {
        // Experimentos, fórmulas y costos no tocan el plano: se guardan aunque corra una secuencia.
        if !matches!(
            command,
            EditCommand::SetExperiment { .. }
                | EditCommand::RemoveExperiment { .. }
                | EditCommand::RecordExperimentRun { .. }
                | EditCommand::SetFormula { .. }
                | EditCommand::RemoveFormula { .. }
                | EditCommand::SetSpreadsheet { .. }
                | EditCommand::RemoveSpreadsheet { .. }
                | EditCommand::SetCells { .. }
                | EditCommand::ShiftSheet { .. }
                | EditCommand::SetCosts { .. }
                | EditCommand::SetManufacturing { .. }
                | EditCommand::SetPackaging { .. }
                | EditCommand::SetReplenishment { .. }
                | EditCommand::SetTransport { .. }
                | EditCommand::SetModules { .. }
        ) {
            self.ensure_idle()?;
        }
        if let EditCommand::SetStages { defs, .. } = command
            && !defs.iter().any(|d| d.id == self.stage)
        {
            return Err(CommandError::InvalidParameter(format!(
                "no se quita la etapa actual ({})",
                self.project.stage_text(self.stage)
            )));
        }
        let edit = plan(command, &self.project, self.grid())?;
        edit.apply(&mut self.project);
        let event = edit.event();
        self.history.record(edit);
        Ok(event)
    }

    /// Si deshacer quitó la etapa actual, la planta vuelve a la primera.
    fn keep_stage(&mut self) {
        if self.project.stage_def(self.stage).is_none() {
            self.stage = self.project.first_stage();
        }
    }

    pub(super) fn undo(&mut self) -> Result<(ElementId, EventKind), CommandError> {
        self.ensure_idle()?;
        let edit = self.history.undo().ok_or(CommandError::NothingToUndo)?;
        edit.apply(&mut self.project);
        self.keep_stage();
        let (source, kind) = edit.event();
        Ok((source, EventKind::Undone(Box::new(kind))))
    }

    pub(super) fn redo(&mut self) -> Result<(ElementId, EventKind), CommandError> {
        self.ensure_idle()?;
        let edit = self.history.redo().ok_or(CommandError::NothingToRedo)?;
        edit.apply(&mut self.project);
        self.keep_stage();
        let (source, kind) = edit.event();
        Ok((source, EventKind::Redone(Box::new(kind))))
    }
}
