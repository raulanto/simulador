//! Órdenes de operación de un interbloqueo: rearmar el enclavado (con la causa ya despejada),
//! puentear con motivo y duración, y terminar el puenteo. Cada una deja su evento.

use super::super::{Change, Plant};
use crate::command::CommandError;
use crate::event::{EventKind, SafetyEvent};
use crate::interlock::{Bypass, InterlockCommand, MAX_BYPASS_S};

impl Plant {
    pub(in crate::plant) fn interlock_command(
        &mut self,
        c: &InterlockCommand,
    ) -> Result<Change, CommandError> {
        let id = c.subject();
        let index = self
            .project
            .interlocks
            .iter()
            .position(|i| &i.id == id)
            .ok_or_else(|| CommandError::UnknownInterlock(id.clone()))?;
        let il = self.project.interlocks[index].clone();
        let event = match c {
            InterlockCommand::Reset { .. } => {
                if !self.runtime(&il).latched {
                    return Err(CommandError::Interlocked(format!(
                        "«{}» no está enclavado",
                        il.description
                    )));
                }
                self.interlock_check(&il)
                    .map_err(|r| CommandError::Interlocked(format!("no se puede rearmar: {r}")))?;
                if let Some(rt) = self.interlocks.get_mut(id) {
                    rt.latched = false;
                    rt.tripped = false;
                }
                SafetyEvent::InterlockReset
            }
            InterlockCommand::Bypass {
                reason, duration_s, ..
            } => {
                if reason.trim().is_empty() {
                    return Err(CommandError::InvalidParameter(
                        "el bypass necesita un motivo".into(),
                    ));
                }
                if !(duration_s.is_finite() && *duration_s > 0.0 && *duration_s <= MAX_BYPASS_S) {
                    return Err(CommandError::InvalidParameter(format!(
                        "el bypass dura de 1 s a {:.0} h",
                        MAX_BYPASS_S / 3600.0
                    )));
                }
                self.project.interlocks[index].bypass = Some(Bypass {
                    reason: reason.trim().into(),
                    by: self.actor.clone(),
                    from_s: self.sim_time_s,
                    until_s: self.sim_time_s + duration_s,
                });
                SafetyEvent::BypassStarted {
                    reason: reason.trim().into(),
                    duration_s: *duration_s,
                }
            }
            InterlockCommand::EndBypass { .. } => {
                if self.project.interlocks[index].bypass.take().is_none() {
                    return Err(CommandError::Interlocked(format!(
                        "«{}» no está en bypass",
                        il.description
                    )));
                }
                SafetyEvent::BypassEnded { expired: false }
            }
        };
        Ok((il.equipment_id, EventKind::Safety(event)))
    }
}
