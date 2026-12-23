//! Aplica un cambio ya validado al proyecto.

use super::Edit;
use super::touches;
use crate::project::Project;

fn insert_at<T>(v: &mut Vec<T>, index: usize, item: T) {
    v.insert(index.min(v.len()), item);
}

/// Crea, reemplaza o borra un elemento de una lista por id: `at` es dónde estaba el de `from`.
fn put<T: Clone>(v: &mut Vec<T>, at: Option<usize>, index: usize, to: Option<&T>) {
    match (at, to) {
        (Some(i), Some(t)) => v[i] = t.clone(),
        (Some(i), None) => {
            v.remove(i);
        }
        (None, Some(t)) => insert_at(v, index, t.clone()),
        (None, None) => {}
    }
}

impl Edit {
    /// Aplica el cambio. Ya fue validado al planearlo.
    pub(crate) fn apply(&self, project: &mut Project) {
        match self {
            Self::Add(p) => {
                insert_at(&mut project.equipment, p.index, p.equipment.clone());
                for (i, s) in &p.sensors {
                    insert_at(&mut project.sensors, *i, s.clone());
                }
                for (i, c) in &p.connections {
                    insert_at(&mut project.connections, *i, c.clone());
                }
            }
            Self::Remove(p) => {
                let id = &p.equipment.id;
                let gone: Vec<_> = p.sensors.iter().map(|(_, s)| s.id.clone()).collect();
                project.connections.retain(|c| !touches(c, id));
                project.sensors.retain(|s| !gone.contains(&s.id));
                project.equipment.retain(|e| &e.id != id);
            }
            Self::Move { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.position = *to;
                }
            }
            Self::Resize { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.size = *to;
                }
            }
            Self::Frame { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    (e.position, e.size) = *to;
                }
            }
            Self::Connect { index, connection } => {
                insert_at(&mut project.connections, *index, connection.clone());
            }
            Self::Disconnect { connection, .. } => {
                project.connections.retain(|c| c.id != connection.id);
            }
            Self::Sequence {
                index,
                before,
                after,
            } => {
                if let Some(id) = before.as_ref().or(after.as_ref()).map(|s| &s.id) {
                    project.sequences.retain(|s| &s.id != id);
                }
                if let Some(s) = after {
                    insert_at(&mut project.sequences, *index, s.clone());
                }
            }
            Self::Style { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.style = (**to).clone();
                }
            }
            Self::Rename { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.tag = to.clone();
                }
            }
            Self::Ports { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.ports = to.clone();
                }
            }
            Self::Anchor { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.mounted_on = to.clone();
                }
            }
            Self::Constraints { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.constraints = *to;
                }
            }
            Self::PipeStyle { id, to, .. } => {
                if let Some(c) = project.connections.iter_mut().find(|c| &c.id == id) {
                    c.style = to.clone();
                }
            }
            Self::Sensor { to, .. } => {
                if let Some(s) = project.sensors.iter_mut().find(|s| s.id == to.id) {
                    *s = (**to).clone();
                }
            }
            Self::Power { id, to, .. } => {
                if let Some(e) = project.equipment_mut(id) {
                    e.power_w = *to;
                }
            }
            Self::Component { index, from, to } => {
                let at = from
                    .as_ref()
                    .and_then(|f| project.catalog.iter().position(|t| t.id == f.id));
                match (at, to) {
                    (Some(i), Some(t)) => project.catalog[i] = (**t).clone(),
                    (Some(i), None) => {
                        project.catalog.remove(i);
                    }
                    (None, Some(t)) => insert_at(&mut project.catalog, *index, (**t).clone()),
                    (None, None) => {}
                }
            }
            Self::Instrument { index, from, to } => {
                let at = from
                    .as_ref()
                    .and_then(|f| project.instruments.iter().position(|t| t.id == f.id));
                put(&mut project.instruments, at, *index, to.as_deref());
            }
            Self::Interlock { index, from, to } => {
                let at = from
                    .as_ref()
                    .and_then(|f| project.interlocks.iter().position(|i| i.id == f.id));
                put(&mut project.interlocks, at, *index, to.as_deref());
            }
            Self::PipeSpec { id, to, .. } => {
                if let Some(c) = project.connections.iter_mut().find(|c| &c.id == id) {
                    c.spec = to.as_deref().cloned();
                }
            }
            Self::PipeClass { index, from, to } => {
                let at = from
                    .as_ref()
                    .and_then(|f| project.pipe_classes.iter().position(|c| c.id == f.id));
                put(&mut project.pipe_classes, at, *index, to.as_deref());
            }
            Self::Warehouse { index, from, to } => {
                let list = &mut project.inventory.warehouses;
                let at = from
                    .as_ref()
                    .and_then(|f| list.iter().position(|w| w.id == f.id));
                put(list, at, *index, to.as_deref());
            }
            Self::MaterialClass { index, from, to } => {
                let list = &mut project.inventory.classes;
                let at = from
                    .as_ref()
                    .and_then(|f| list.iter().position(|c| c.id == f.id));
                put(list, at, *index, to.as_deref());
            }
            Self::ClassOf { material, to, .. } => {
                if let Some(m) = project
                    .inventory
                    .materials
                    .iter_mut()
                    .find(|m| &m.id == material)
                {
                    m.class = to.clone();
                }
            }
            Self::Drawing { to, .. } => project.drawing = (**to).clone(),
            Self::Electrical { to, .. } => project.electrical = (**to).clone(),
            Self::Experiments { to, .. } => project.experiments = (**to).clone(),
            Self::Formulas { to, .. } => project.formulas = (**to).clone(),
            Self::Costs { to, .. } => project.costs = (**to).clone(),
            Self::Manufacturing { to, .. } => project.manufacturing = (**to).clone(),
            Self::Packaging { to, .. } => project.packaging = (**to).clone(),
            Self::Supply { to, .. } => project.supply = (**to).clone(),
            Self::Transport { to, .. } => project.transport = (**to).clone(),
            Self::Modules { to, .. } => project.modules = to.clone(),
            Self::Stages { to, .. } => {
                project.stage_defs = to.0.clone();
                project.stages = to.1.clone();
            }
            Self::Mount { index, from, to } => {
                let at = from
                    .as_ref()
                    .and_then(|f| project.sensors.iter().position(|s| s.id == f.id));
                put(&mut project.sensors, at, *index, to.as_deref());
            }
            Self::Info { to, .. } => {
                project.name = to.0.clone();
                project.settings = to.1.clone();
            }
            Self::Restack { to, .. } => {
                let rank = |id: &crate::id::ElementId| {
                    to.iter().position(|x| x == id).unwrap_or(usize::MAX)
                };
                project.equipment.sort_by_key(|e| rank(&e.id));
            }
            Self::Batch { edits, .. } => {
                for edit in edits {
                    edit.apply(project);
                }
            }
        }
    }
}
