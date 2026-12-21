//! Las tuberías en marcha: problemas programados (modo prueba) y los eventos de lo que
//! observa el motor, una vez por episodio; la merma se avisa cada `LOSS_STEP_L`.

use std::collections::{BTreeMap, BTreeSet};

use super::{Change, Plant};
use crate::command::CommandError;
use crate::event::{EventKind, PipingEvent, Severity};
use crate::id::ElementId;
use crate::piping::{Observation, PipeCommand, PipeObservation};
use crate::project::Mode;

/// Cada cuántos litros perdidos se deja un evento de merma.
const LOSS_STEP_L: f64 = 1.0;

#[derive(Debug, Clone, Default)]
pub(super) struct Runtime {
    /// Episodios avisados que siguen en curso.
    seen: BTreeSet<(ElementId, u8)>,
    /// Merma acumulada por línea, L, y la última avisada.
    lost: BTreeMap<ElementId, (f64, f64)>,
}

impl Plant {
    pub(super) fn pipe_command(&mut self, c: &PipeCommand) -> Result<Change, CommandError> {
        if self.project.mode == Mode::Real {
            return Err(CommandError::RealMode);
        }
        let id = c.subject().clone();
        let line = self
            .project
            .connections
            .iter_mut()
            .find(|l| l.id == id)
            .ok_or_else(|| CommandError::UnknownConnection(id.clone()))?;
        match c {
            PipeCommand::SetFault { fault, .. } => {
                if let Some(why) = fault.fault.problem() {
                    return Err(CommandError::InvalidParameter(why.into()));
                }
                if !fault.start_s.is_finite() || fault.duration_s.is_some_and(|d| d <= 0.0) {
                    return Err(CommandError::InvalidParameter(
                        "el inicio y la duración deben ser positivos".into(),
                    ));
                }
                line.fault = Some(*fault);
                Ok((
                    id,
                    EventKind::Piping(PipingEvent::FaultSet {
                        label: fault.fault.label(),
                        start_s: fault.start_s,
                    }),
                ))
            }
            PipeCommand::ClearFault { .. } => {
                line.fault = None;
                self.piping.seen.retain(|(s, _)| s != &id);
                Ok((id, EventKind::Piping(PipingEvent::FaultCleared)))
            }
        }
    }

    /// Lo que observó el motor en el último paso.
    pub fn observe_piping(&mut self, observations: &[PipeObservation]) {
        let now: BTreeSet<(ElementId, u8)> = observations
            .iter()
            .map(|o| (o.source.clone(), o.what.key()))
            .collect();
        for o in observations {
            if let Observation::Lost { litres } = o.what {
                let (total, told) = self.piping.lost.entry(o.source.clone()).or_default();
                *total += litres;
                if *total - *told >= LOSS_STEP_L {
                    *told = *total;
                    let litres = *total;
                    self.emit(
                        o.source.clone(),
                        Severity::Warning,
                        EventKind::Piping(PipingEvent::Loss { litres }),
                    );
                }
                continue;
            }
            if self.piping.seen.contains(&(o.source.clone(), o.what.key())) {
                continue;
            }
            let (severity, event) = match o.what {
                Observation::Cavitation { npsh_a_m, npsh_r_m } => (
                    Severity::Warning,
                    PipingEvent::Cavitation { npsh_a_m, npsh_r_m },
                ),
                Observation::WaterHammer { surge_bar, pn_bar } => (
                    if surge_bar > pn_bar {
                        Severity::Critical
                    } else {
                        Severity::Warning
                    },
                    PipingEvent::WaterHammer { surge_bar, pn_bar },
                ),
                Observation::Rupture => (Severity::Critical, PipingEvent::Rupture),
                Observation::Frozen { temp_c } => {
                    (Severity::Critical, PipingEvent::Frozen { temp_c })
                }
                Observation::Velocity { v, lo, hi } => {
                    (Severity::Info, PipingEvent::Velocity { v, lo, hi })
                }
                Observation::Lost { .. } => continue,
            };
            self.emit(o.source.clone(), severity, EventKind::Piping(event));
        }
        // El golpe de ariete es instantáneo: no queda «en curso».
        self.piping.seen = now.into_iter().filter(|(_, k)| *k != 1).collect();
    }

    /// Merma acumulada de una línea por fugas y rupturas, L.
    pub fn pipe_loss_l(&self, id: &ElementId) -> f64 {
        self.piping.lost.get(id).map_or(0.0, |l| l.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::piping::{PipeFault, ScheduledFault};
    use crate::plant::run_tests::run;
    use crate::test_support::project;

    fn plant() -> Plant {
        Plant::new(project(), jiff::Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn fault_is_set_and_cleared_with_events() {
        let mut p = plant();
        let set = Command::Pipe(PipeCommand::SetFault {
            connection_id: ElementId::new("l-1"),
            fault: ScheduledFault {
                fault: PipeFault::Leak { pct: 20.0 },
                start_s: 0.0,
                duration_s: None,
            },
        });
        assert!(run(&mut p, set).is_ok());
        assert!(p.project.connections[0].fault.is_some());
        let bad = Command::Pipe(PipeCommand::SetFault {
            connection_id: ElementId::new("l-1"),
            fault: ScheduledFault {
                fault: PipeFault::Leak { pct: 0.0 },
                start_s: 0.0,
                duration_s: None,
            },
        });
        assert!(run(&mut p, bad).is_err());
        let clear = Command::Pipe(PipeCommand::ClearFault {
            connection_id: ElementId::new("l-1"),
        });
        assert!(run(&mut p, clear).is_ok());
        assert!(p.project.connections[0].fault.is_none());
    }

    #[test]
    fn observations_are_reported_once_per_episode() {
        let mut p = plant();
        let obs = |what| PipeObservation {
            source: ElementId::new("l-1"),
            what,
        };
        let count = |p: &Plant| {
            p.log()
                .all()
                .iter()
                .filter(|e| matches!(e.kind, EventKind::Piping(_)))
                .count()
        };
        p.observe_piping(&[obs(Observation::Rupture)]);
        p.observe_piping(&[obs(Observation::Rupture)]);
        assert_eq!(count(&p), 1);
        p.observe_piping(&[]);
        p.observe_piping(&[obs(Observation::Rupture)]);
        assert_eq!(count(&p), 2);
        for _ in 0..4 {
            p.observe_piping(&[obs(Observation::Lost { litres: 0.3 })]);
        }
        assert_eq!(count(&p), 3);
        assert!((p.pipe_loss_l(&ElementId::new("l-1")) - 1.2).abs() < 1e-9);
    }
}
