//! Paro de emergencia, fallas simuladas y modo de operación.

use super::{Change, PLANT_SOURCE, Plant};
use crate::command::CommandError;
use crate::equipment::EquipmentState;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::project::Mode;
use crate::sequence::RunStatus;

impl Plant {
    /// Apaga todo, aborta la secuencia y bloquea los arranques hasta restablecer.
    pub(super) fn emergency_stop(&mut self) -> Change {
        self.emergency = true;
        if let Some(run) = &mut self.run
            && !run.status.is_over()
        {
            run.status = RunStatus::Aborted;
            let id = run.sequence_id.clone();
            let reason = "paro de emergencia".to_string();
            self.emit(id, Severity::Warning, EventKind::SequenceAborted { reason });
        }
        let running: Vec<(ElementId, EquipmentState)> = self
            .project
            .equipment
            .iter()
            .filter(|e| matches!(e.state, EquipmentState::On | EquipmentState::Pending))
            .map(|e| (e.id.clone(), e.state))
            .collect();
        for (id, from) in running {
            self.set_state(&id, EquipmentState::Off);
            let to = EquipmentState::Off;
            self.emit(
                id,
                Severity::Warning,
                EventKind::EquipmentStateChanged { from, to },
            );
        }
        (ElementId::new(PLANT_SOURCE), EventKind::EmergencyStop)
    }

    pub(super) fn reset_emergency(&mut self) -> Result<Change, CommandError> {
        self.emergency = false;
        Ok((ElementId::new(PLANT_SOURCE), EventKind::EmergencyReset))
    }

    pub(super) fn inject_fault(&mut self, id: &ElementId) -> Result<Change, CommandError> {
        if self.project.mode == Mode::Real {
            return Err(CommandError::RealMode);
        }
        if self.project.equipment(id).is_none() {
            return Err(CommandError::UnknownEquipment(id.clone()));
        }
        self.set_state(id, EquipmentState::Fault);
        Ok((id.clone(), EventKind::FaultInjected))
    }

    pub(super) fn set_sensor_fault(
        &mut self,
        id: &ElementId,
        fault: Option<crate::sensor::SensorFault>,
    ) -> Result<Change, CommandError> {
        if self.project.mode == Mode::Real {
            return Err(CommandError::RealMode);
        }
        let sensor = self
            .project
            .sensor(id)
            .ok_or_else(|| CommandError::UnknownSensor(id.clone()))?;
        if fault == Some(crate::sensor::SensorFault::LowBattery) {
            let wireless = sensor.instrument.as_ref().is_some_and(|i| {
                self.project
                    .instruments
                    .iter()
                    .any(|t| &t.id == i && t.signal == crate::catalog::Signal::Wireless)
            });
            if !wireless {
                return Err(CommandError::InvalidParameter(
                    "solo un transmisor inalámbrico tiene batería".into(),
                ));
            }
        }
        let Some(sensor) = self.project.sensors.iter_mut().find(|s| &s.id == id) else {
            return Err(CommandError::UnknownSensor(id.clone()));
        };
        sensor.fault = fault;
        Ok((id.clone(), EventKind::SensorFaultSet { fault }))
    }

    pub(super) fn reset_fault(&mut self, id: &ElementId) -> Result<Change, CommandError> {
        match self.project.equipment(id).map(|e| e.state) {
            None => Err(CommandError::UnknownEquipment(id.clone())),
            Some(EquipmentState::Fault) => {
                self.set_state(id, EquipmentState::Off);
                Ok((id.clone(), EventKind::FaultReset))
            }
            Some(_) => Err(CommandError::NotFaulted(id.clone())),
        }
    }

    /// Al pasar a modo real se aborta la secuencia y se apaga todo: no hay hardware que operar.
    pub(super) fn set_mode(&mut self, mode: Mode) -> Result<Change, CommandError> {
        if mode == Mode::Real && self.project.mode == Mode::Test {
            let _ = self.emergency_stop();
            self.emergency = false;
        }
        self.project.mode = mode;
        Ok((
            ElementId::new(PLANT_SOURCE),
            EventKind::ModeChanged { mode },
        ))
    }
}

impl Plant {
    pub(super) fn reset_simulation(&mut self) -> Change {
        let _ = self.emergency_stop();
        let stuck: Vec<ElementId> = self
            .project
            .equipment
            .iter()
            .filter(|e| e.state != EquipmentState::Off)
            .map(|e| e.id.clone())
            .collect();
        for id in stuck {
            self.set_state(&id, EquipmentState::Off);
        }
        self.emergency = false;
        self.run = None;
        self.stats = Default::default();
        self.mfg = Default::default();
        self.mfg.since_s = self.sim_time_s;
        self.pack = Default::default();
        self.supply = Default::default();
        self.transport = Default::default();
        self.alerts = crate::alert::AlertBook::default();
        self.readings.clear();
        self.stage = self.project.first_stage();
        self.stage_started_s = self.sim_time_s;
        (ElementId::new(PLANT_SOURCE), EventKind::SimulationReset)
    }
}
