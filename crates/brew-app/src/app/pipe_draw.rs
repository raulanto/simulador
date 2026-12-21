//! Girar y espejar equipos, y trazar una tubería con clics: clic en una salida, clics en el
//! plano para los quiebres (ajustados a la cuadrícula), clic en una entrada para terminar.
//! Retroceso quita el último quiebre y Esc suelta el trazo.

use brew_core::style::orient;
use brew_core::{EditCommand, PortRef, PositionMm};

use super::{Gesture, PlantWindow};

impl PlantWindow {
    /// Gira lo seleccionado `quarters` cuartos de vuelta (negativo: al revés) y lo espeja si
    /// `mirror`. Todo en un solo paso de deshacer.
    pub fn turn_selection(&mut self, quarters: i32, mirror: bool) {
        let Ok(plant) = &self.plant else { return };
        let commands: Vec<_> = self
            .selection()
            .iter()
            .filter_map(|id| plant.project.equipment(id))
            .flat_map(|e| {
                let (style, position, size) = orient::turned(e, quarters, mirror);
                [
                    EditCommand::SetStyle {
                        equipment_id: e.id.clone(),
                        style,
                    },
                    EditCommand::SetFrame {
                        equipment_id: e.id.clone(),
                        position,
                        size,
                    },
                ]
            })
            .collect();
        if commands.is_empty() {
            self.status = Some("Elige un equipo para girarlo o espejarlo".into());
            return;
        }
        let label = if mirror { "Espejar" } else { "Girar" };
        self.edit(EditCommand::Batch {
            label: label.into(),
            commands,
        });
    }

    /// `count` copias de lo seleccionado en fila (`across`) o en columna, separadas por su
    /// propio ancho o alto más un paso de cuadrícula. Un solo paso de deshacer; las copias
    /// quedan seleccionadas.
    pub fn duplicate_series(&mut self, count: u32, across: bool) {
        let Ok(plant) = &self.plant else { return };
        let gap = plant.grid().step_mm.max(100.0);
        let before = plant.project.equipment.len();
        let commands: Vec<_> = self
            .selection()
            .iter()
            .filter_map(|id| plant.project.equipment(id))
            .flat_map(|e| {
                let step = if across {
                    PositionMm {
                        x: e.size.width + gap,
                        y: 0.0,
                    }
                } else {
                    PositionMm {
                        x: 0.0,
                        y: e.size.height + gap,
                    }
                };
                (1..=count).map(move |k| EditCommand::Duplicate {
                    equipment_id: e.id.clone(),
                    offset: PositionMm {
                        x: step.x * f64::from(k),
                        y: step.y * f64::from(k),
                    },
                })
            })
            .collect();
        if commands.is_empty() {
            return;
        }
        self.edit(EditCommand::Batch {
            label: "Duplicar en serie".into(),
            commands,
        });
        if let Ok(plant) = &self.plant {
            let new = plant
                .project
                .equipment
                .iter()
                .skip(before)
                .map(|e| e.id.clone());
            let new: Vec<_> = new.collect();
            if !new.is_empty() {
                self.select_all_of(new);
            }
        }
    }

    /// Clic en una salida (empieza el trazo) o en una entrada (lo termina con sus quiebres).
    pub fn press_port(&mut self, port: PortRef, out: bool) {
        match (out, self.gesture.clone()) {
            (true, _) => {
                self.status = Some(format!(
                    "Trazando desde {}.{}: clic en el plano pone un quiebre, clic en una entrada \
                     termina; Retroceso quita el último quiebre y Esc cancela",
                    port.element_id, port.port_id
                ));
                self.gesture = Gesture::Wiring {
                    from: port,
                    points: Vec::new(),
                };
            }
            (false, Gesture::Wiring { from, points }) => {
                self.gesture = Gesture::Idle;
                self.edit(if points.is_empty() {
                    EditCommand::Connect { from, to: port }
                } else {
                    EditCommand::ConnectThrough {
                        from,
                        to: port,
                        waypoints: points,
                    }
                });
            }
            (false, _) => self.status = Some("Empieza la conexión en una salida".into()),
        }
    }

    /// Un clic en el plano mientras se traza: un quiebre. Devuelve si se usó.
    pub fn wiring_click(&mut self, at: (f32, f32)) -> bool {
        let p = self.snapped(self.to_plan_mm(at));
        let Gesture::Wiring { points, .. } = &mut self.gesture else {
            return false;
        };
        points.push(p);
        true
    }

    /// Retroceso mientras se traza: quita el último quiebre. Devuelve si se usó.
    pub fn wiring_back(&mut self) -> bool {
        let Gesture::Wiring { points, .. } = &mut self.gesture else {
            return false;
        };
        points.pop();
        true
    }

    /// Quiebres del trazo en curso.
    pub fn wiring_points(&self) -> Option<(&PortRef, &[PositionMm])> {
        match &self.gesture {
            Gesture::Wiring { from, points } => Some((from, points)),
            _ => None,
        }
    }
}
