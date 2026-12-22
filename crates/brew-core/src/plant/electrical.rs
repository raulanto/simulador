//! La capa eléctrica en marcha: un equipo sin tensión (su circuito disparado) no enciende; la
//! protección dispara a mano (modo prueba) o sola si lo encendido pasa su corriente nominal,
//! y entonces apaga sus cargas. Rearmarla no las vuelve a encender.

use super::{Change, Plant};
use crate::command::CommandError;
use crate::electrical::{ElectricalCommand, load};
use crate::equipment::EquipmentState;
use crate::event::{EventKind, Severity};
use crate::id::ElementId;
use crate::project::Mode;

impl Plant {
    pub(super) fn electrical_command(
        &mut self,
        c: &ElectricalCommand,
    ) -> Result<Change, CommandError> {
        if self.project.mode == Mode::Real {
            return Err(CommandError::RealMode);
        }
        let id = c.subject().clone();
        if self.project.electrical.circuit(&id).is_none() {
            return Err(CommandError::InvalidParameter(format!(
                "no hay circuito {id}"
            )));
        }
        match c {
            ElectricalCommand::Trip { .. } => Ok(self.trip_circuit(&id, "disparo simulado")),
            ElectricalCommand::Reset { .. } => {
                if let Some(c) = self
                    .project
                    .electrical
                    .circuits
                    .iter_mut()
                    .find(|c| c.id == id)
                {
                    c.tripped = false;
                }
                Ok((id, EventKind::CircuitReset))
            }
        }
    }

    /// Por qué un equipo no puede encender por falta de tensión.
    pub(super) fn unpowered(&self, equipment: &ElementId) -> Option<String> {
        let el = &self.project.electrical;
        (!el.energized(equipment)).then(|| {
            let tag = el.circuit_of(equipment).map_or("", |c| c.tag.as_str());
            format!("sin tensión: la protección {tag} está disparada")
        })
    }

    /// Dispara la protección y apaga lo que alimenta (cada apagado deja su evento).
    fn trip_circuit(&mut self, id: &ElementId, reason: &str) -> Change {
        let mut loads = Vec::new();
        if let Some(c) = self
            .project
            .electrical
            .circuits
            .iter_mut()
            .find(|c| &c.id == id)
        {
            c.tripped = true;
            loads = c.loads.clone();
        }
        let mut off = Vec::new();
        for l in &loads {
            let Some(e) = self.project.equipment(l) else {
                continue;
            };
            off.push(e.tag.clone());
            let from = e.state;
            if from == EquipmentState::On {
                self.set_state(l, EquipmentState::Off);
                self.emit(
                    l.clone(),
                    Severity::Warning,
                    EventKind::EquipmentStateChanged {
                        from,
                        to: EquipmentState::Off,
                    },
                );
            }
        }
        (
            id.clone(),
            EventKind::CircuitTripped {
                reason: reason.to_string(),
                loads: off,
            },
        )
    }

    /// Cada paso: la protección dispara si lo encendido pide más que su corriente nominal.
    pub(super) fn trip_overloads(&mut self) {
        let over: Vec<(ElementId, String)> = self
            .project
            .electrical
            .circuits
            .iter()
            .filter(|c| !c.tripped)
            .filter_map(|c| {
                let l = load(&self.project, c, true);
                (l.current_a > c.protection.rating_a).then(|| {
                    (
                        c.id.clone(),
                        format!(
                            "sobrecarga de {:.1} A en {:.0} A",
                            l.current_a, c.protection.rating_a
                        ),
                    )
                })
            })
            .collect();
        for (id, why) in over {
            let (source, kind) = self.trip_circuit(&id, &why);
            self.emit(source, Severity::Critical, kind);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::command::Command;
    use crate::electrical::ElectricalCommand;
    use crate::equipment::EquipmentState;
    use crate::equipment::anchor::tests::with_loose_heater;
    use crate::id::ElementId;
    use crate::plant::Plant;
    use jiff::Timestamp;

    fn user() -> crate::event::UserId {
        crate::event::UserId("admin".into())
    }

    #[test]
    fn a_tripped_circuit_turns_its_loads_off_and_keeps_them_off_until_reset() {
        let mut p = with_loose_heater();
        if let Some(e) = p.equipment.iter_mut().find(|e| e.id.0 == "eh-1") {
            e.power_w = Some(5500.0);
        }
        p.electrical = crate::electrical::tests::sample(&["eh-1"], 25.0);
        let mut plant = Plant::new(p, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
        let eh = ElementId::new("eh-1");
        let c1 = ElementId::new("c1");
        let run = |plant: &mut Plant, c: Command| {
            plant.execute(c, user(), Timestamp::UNIX_EPOCH).map(|_| ())
        };
        assert!(
            run(
                &mut plant,
                Command::TurnOn {
                    equipment_id: eh.clone()
                }
            )
            .is_ok()
        );
        assert!(
            run(
                &mut plant,
                Command::Electrical(ElectricalCommand::Trip {
                    circuit_id: c1.clone()
                })
            )
            .is_ok()
        );
        assert_eq!(
            plant.project.equipment(&eh).map(|e| e.state),
            Some(EquipmentState::Off)
        );
        assert!(
            run(
                &mut plant,
                Command::TurnOn {
                    equipment_id: eh.clone()
                }
            )
            .is_err(),
            "sin tensión"
        );
        assert!(
            run(
                &mut plant,
                Command::Electrical(ElectricalCommand::Reset {
                    circuit_id: c1.clone()
                })
            )
            .is_ok()
        );
        assert!(
            run(
                &mut plant,
                Command::TurnOn {
                    equipment_id: eh.clone()
                }
            )
            .is_ok()
        );
        // Con una protección chica, el paso la dispara por sobrecarga.
        plant.project.electrical.circuits[0].protection.rating_a = 16.0;
        plant.tick(1.0, Default::default(), Timestamp::UNIX_EPOCH);
        assert!(plant.project.electrical.circuits[0].tripped);
        assert_eq!(
            plant.project.equipment(&eh).map(|e| e.state),
            Some(EquipmentState::Off)
        );
    }
}
