//! Diseño del plano: selección múltiple, alinear y distribuir, mover con flechas, duplicar,
//! copiar y pegar, borrar, y cambios de marco y aspecto. Todo sale como `EditCommand`.

use brew_core::{EditCommand, ElementId, Equipment, PositionMm, SizeMm, Style};
use ely_gpui_component::canvas::{Align, Frame, aligned};

use super::PlantWindow;

impl PlantWindow {
    /// Con `add` (Mayús) suma o quita de la selección; si no, la reemplaza.
    pub fn select(&mut self, id: ElementId, add: bool) {
        self.selected_pipe = None;
        (self.picked, self.selected) = picked_after(std::mem::take(&mut self.picked), id, add);
    }

    /// Selecciona exactamente `ids` (panel de capas).
    pub fn select_all_of(&mut self, ids: Vec<ElementId>) {
        self.selected = ids.last().cloned();
        self.picked = ids;
    }

    /// Lo seleccionado, en el orden en que se eligió.
    pub fn selection(&self) -> Vec<ElementId> {
        match &self.selected {
            Some(s) if !self.picked.contains(s) => vec![s.clone()],
            _ => self.picked.clone(),
        }
    }

    fn chosen(&self) -> Vec<Equipment> {
        let Ok(plant) = &self.plant else {
            return vec![];
        };
        self.selection()
            .iter()
            .filter_map(|id| plant.project.equipment(id).cloned())
            .collect()
    }

    pub fn align(&mut self, how: Align) {
        let chosen = self.chosen();
        if chosen.len() < how.least() {
            self.status = Some(format!(
                "Elige al menos {} equipos (Mayús + clic)",
                how.least()
            ));
            return;
        }
        let before: Vec<Frame> = chosen.iter().map(mm_frame).collect();
        let after = aligned(&before, how);
        let commands = chosen
            .iter()
            .zip(after)
            .map(|(e, f)| EditCommand::SetFrame {
                equipment_id: e.id.clone(),
                position: PositionMm {
                    x: f64::from(f.x),
                    y: f64::from(f.y),
                },
                size: SizeMm {
                    width: f64::from(f.w),
                    height: f64::from(f.h),
                },
            })
            .collect();
        self.edit(EditCommand::Batch {
            label: "Alinear".into(),
            commands,
        });
    }

    /// Mueve lo seleccionado `dx`, `dy` mm exactos.
    pub fn nudge(&mut self, dx: f64, dy: f64) {
        let commands: Vec<EditCommand> = self
            .chosen()
            .iter()
            .map(|e| EditCommand::SetFrame {
                equipment_id: e.id.clone(),
                position: PositionMm {
                    x: e.position.x + dx,
                    y: e.position.y + dy,
                },
                size: e.size,
            })
            .collect();
        if !commands.is_empty() {
            self.edit(EditCommand::Batch {
                label: "Mover con el teclado".into(),
                commands,
            });
        }
    }

    fn duplicate_ids(&mut self, ids: Vec<ElementId>, label: &str) {
        let Ok(plant) = &self.plant else { return };
        let step = plant.grid().step_mm.max(10.0);
        let before = plant.project.equipment.len();
        let commands: Vec<EditCommand> = ids
            .into_iter()
            .map(|equipment_id| EditCommand::Duplicate {
                equipment_id,
                offset: PositionMm { x: step, y: step },
            })
            .collect();
        if commands.is_empty() {
            return;
        }
        self.edit(EditCommand::Batch {
            label: label.into(),
            commands,
        });
        // Las copias quedan seleccionadas.
        if let Ok(plant) = &self.plant {
            let new: Vec<ElementId> = plant
                .project
                .equipment
                .iter()
                .skip(before)
                .map(|e| e.id.clone())
                .collect();
            if !new.is_empty() {
                self.select_all_of(new);
            }
        }
    }

    pub fn duplicate(&mut self) {
        self.duplicate_ids(self.selection(), "Duplicar");
    }

    pub fn copy(&mut self) {
        self.clipboard = self.selection();
        self.status = Some(format!("{} equipo(s) copiados", self.clipboard.len()));
    }

    pub fn paste(&mut self) {
        self.duplicate_ids(self.clipboard.clone(), "Pegar");
    }

    pub fn delete_selection(&mut self) {
        let commands: Vec<EditCommand> = self
            .selection()
            .into_iter()
            .map(|equipment_id| EditCommand::RemoveEquipment { equipment_id })
            .collect();
        if !commands.is_empty() {
            self.edit(EditCommand::Batch {
                label: "Borrar".into(),
                commands,
            });
        }
    }

    /// Cambia el aspecto de `id` a partir del actual.
    pub fn restyle(&mut self, id: &ElementId, change: impl FnOnce(&mut Style)) {
        let Ok(plant) = &self.plant else { return };
        let Some(mut style) = plant.project.equipment(id).map(|e| e.style.clone()) else {
            return;
        };
        change(&mut style);
        self.edit(EditCommand::SetStyle {
            equipment_id: id.clone(),
            style,
        });
    }

    /// Cambia el marco de `id` a partir del actual, con medidas exactas.
    pub fn reframe(&mut self, id: &ElementId, change: impl FnOnce(&mut PositionMm, &mut SizeMm)) {
        let Ok(plant) = &self.plant else { return };
        let Some((mut position, mut size)) =
            plant.project.equipment(id).map(|e| (e.position, e.size))
        else {
            return;
        };
        change(&mut position, &mut size);
        self.edit(EditCommand::SetFrame {
            equipment_id: id.clone(),
            position,
            size,
        });
    }
}

/// Selección después de un clic en `id`: sin `add` la reemplaza; con `add` (Mayús) lo suma o lo
/// quita. Devuelve lo elegido y el principal (el último).
pub fn picked_after(
    mut picked: Vec<ElementId>,
    id: ElementId,
    add: bool,
) -> (Vec<ElementId>, Option<ElementId>) {
    if !add {
        return (vec![id.clone()], Some(id));
    }
    if let Some(i) = picked.iter().position(|p| p == &id) {
        picked.remove(i);
    } else {
        picked.push(id);
    }
    let main = picked.last().cloned();
    (picked, main)
}

/// Marco en mm, en el tipo de Ely, para sus cálculos de alineación.
fn mm_frame(e: &Equipment) -> Frame {
    Frame::new(
        e.position.x as f32,
        e.position.y as f32,
        e.size.width as f32,
        e.size.height as f32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> ElementId {
        ElementId::new(s)
    }

    #[test]
    fn shift_click_adds_and_removes_and_a_plain_click_replaces() {
        let (p, main) = picked_after(vec![], id("a"), false);
        assert_eq!((p.clone(), main), (vec![id("a")], Some(id("a"))));
        let (p, main) = picked_after(p, id("b"), true);
        assert_eq!((p.clone(), main), (vec![id("a"), id("b")], Some(id("b"))));
        let (p, main) = picked_after(p, id("b"), true);
        assert_eq!((p.clone(), main), (vec![id("a")], Some(id("a"))));
        let (p, main) = picked_after(p, id("a"), true);
        assert_eq!((p.clone(), main), (vec![], None));
        let (p, _) = picked_after(vec![id("a"), id("b")], id("c"), false);
        assert_eq!(p, vec![id("c")]);
    }
}
