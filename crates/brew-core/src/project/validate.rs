//! Coherencia interna del proyecto: ids únicos, referencias que existen y parámetros con sentido.

use std::collections::HashSet;

use super::{Project, SCHEMA_VERSION};
use crate::condition::Condition;
use crate::connection::{Connection, Port, PortRef};
use crate::error::ProjectError;
use crate::id::ElementId;
use crate::sensor::Sensor;

impl Project {
    pub fn validate(&self) -> Result<(), ProjectError> {
        if self.schema != SCHEMA_VERSION {
            return Err(ProjectError::Schema {
                found: self.schema,
                expected: SCHEMA_VERSION,
            });
        }
        self.validate_unique()?;
        self.validate_references()?;
        for e in &self.equipment {
            if !(e.size.width > 0.0 && e.size.height > 0.0) {
                return Err(ProjectError::InvalidSize(e.id.clone()));
            }
            if let Some(on) = &e.mounted_on {
                self.require_equipment(&e.tag, on)?;
            }
            if let Some(t) = &e.component
                && self.component(t).is_none()
            {
                return Err(ProjectError::UnknownReference {
                    owner: e.tag.clone(),
                    id: t.clone(),
                });
            }
        }
        if let Some(problem) = self.settings.problems().first() {
            return Err(ProjectError::InvalidSettings(problem.text.clone()));
        }
        if let Some(problem) = self
            .inventory
            .warehouse_problem()
            .or_else(|| self.inventory.class_problem())
        {
            return Err(ProjectError::InvalidCatalog(problem));
        }
        if let Some(problem) = self.catalog.iter().find_map(|t| t.problem()) {
            return Err(ProjectError::InvalidCatalog(problem));
        }
        if let Some(problem) = self
            .instruments
            .iter()
            .find_map(|t| t.problem().map(|p| format!("{}: {p}", t.name)))
        {
            return Err(ProjectError::InvalidCatalog(problem));
        }
        let mut ids: Vec<&ElementId> = self.instruments.iter().map(|t| &t.id).collect();
        ids.sort();
        if let Some(w) = ids.windows(2).find(|w| w[0] == w[1]) {
            return Err(ProjectError::DuplicateId(w[0].clone()));
        }
        for s in &self.sensors {
            self.validate_sensor(s)?;
        }
        for c in &self.connections {
            if !self.port(c, &c.from)?.can_feed(self.port(c, &c.to)?) {
                return Err(ProjectError::IncompatiblePorts(c.id.clone()));
            }
        }
        for i in &self.interlocks {
            self.require_equipment(&i.description, &i.equipment_id)?;
            self.validate_conditions(&i.description, &i.conditions)?;
            if let Some((field, text)) = i.problems(self).into_iter().next() {
                return Err(ProjectError::InvalidInterlock(format!(
                    "«{}», {field}: {text}",
                    i.description
                )));
            }
        }
        for c in &self.pipe_classes {
            if let Some((field, text)) = c.problems().into_iter().next() {
                return Err(ProjectError::InvalidPipe(format!(
                    "clase {}, {field}: {text}",
                    c.code
                )));
            }
        }
        for c in &self.connections {
            let errors = c
                .spec
                .as_ref()
                .map(|s| crate::piping::check::spec_errors(self, s));
            if let Some((field, text)) = errors.and_then(|e| e.into_iter().next()) {
                return Err(ProjectError::InvalidPipe(format!(
                    "{}, {field}: {text}",
                    c.id
                )));
            }
        }
        for r in &self.stages {
            let owner = &self.stage_code(r.stage);
            self.validate_conditions(owner, &r.entry)?;
            self.validate_conditions(owner, &r.exit)?;
        }
        for seq in &self.sequences {
            for step in &seq.steps {
                for a in &step.actions {
                    self.require_equipment(&step.label, &a.equipment_id)?;
                }
                self.validate_conditions(&step.label, &step.advance)?;
                if !(step.timeout_s.is_finite() && step.timeout_s >= 0.0) {
                    return Err(ProjectError::InvalidStep(step.label.clone()));
                }
                self.validate_params(step)?;
            }
            seq.validate_links()?;
        }
        Ok(())
    }

    fn validate_unique(&self) -> Result<(), ProjectError> {
        let mut ids = HashSet::new();
        let mut tags = HashSet::new();
        let elements = self
            .equipment
            .iter()
            .map(|e| (&e.id, Some(&e.tag)))
            .chain(self.sensors.iter().map(|s| (&s.id, Some(&s.tag))))
            .chain(self.connections.iter().map(|c| (&c.id, None)))
            .chain(self.sequences.iter().map(|s| (&s.id, None)))
            .chain(self.interlocks.iter().map(|i| (&i.id, None)));
        for (id, tag) in elements {
            if !ids.insert(id) {
                return Err(ProjectError::DuplicateId(id.clone()));
            }
            if let Some(tag) = tag
                && !tags.insert(tag)
            {
                return Err(ProjectError::DuplicateTag(tag.clone()));
            }
        }
        Ok(())
    }

    fn require_equipment(&self, owner: &str, id: &crate::ElementId) -> Result<(), ProjectError> {
        match self.equipment(id) {
            Some(_) => Ok(()),
            None => Err(ProjectError::UnknownReference {
                owner: owner.into(),
                id: id.clone(),
            }),
        }
    }

    fn validate_conditions(
        &self,
        owner: &str,
        conditions: &[Condition],
    ) -> Result<(), ProjectError> {
        for c in conditions {
            if let Some(id) = c.sensor() {
                let s = self
                    .sensor(id)
                    .ok_or_else(|| ProjectError::UnknownReference {
                        owner: owner.into(),
                        id: id.clone(),
                    })?;
                let value = c.value().unwrap_or(s.range.min);
                if !(s.range.min..=s.range.max).contains(&value) {
                    return Err(ProjectError::OutOfRange {
                        owner: owner.into(),
                        tag: s.tag.clone(),
                        value,
                        min: s.range.min,
                        max: s.range.max,
                    });
                }
            }
            if let Some(id) = c.equipment() {
                self.require_equipment(owner, id)?;
            }
        }
        Ok(())
    }

    fn validate_sensor(&self, s: &Sensor) -> Result<(), ProjectError> {
        if self.equipment(&s.equipment_id).is_none() {
            return Err(ProjectError::UnknownEquipment {
                sensor: s.id.clone(),
                equipment: s.equipment_id.clone(),
            });
        }
        if let Some(m) = &s.pipe
            && (self.connections.iter().all(|c| c.id != m.connection_id)
                || !(0.0..=100.0).contains(&m.at_pct))
        {
            return Err(ProjectError::UnknownReference {
                owner: s.tag.clone(),
                id: m.connection_id.clone(),
            });
        }
        if s.unit != s.kind.unit() {
            return Err(ProjectError::WrongUnit {
                sensor: s.id.clone(),
                found: s.unit.symbol(),
                expected: s.kind.unit().symbol(),
            });
        }
        if !s.has_valid_params() {
            return Err(ProjectError::InvalidSensor(s.id.clone()));
        }
        if let Some(id) = &s.instrument {
            let t = self
                .instrument(id)
                .ok_or_else(|| ProjectError::UnknownReference {
                    owner: s.tag.clone(),
                    id: id.clone(),
                })?;
            if t.variable != s.kind {
                return Err(ProjectError::InvalidCatalog(format!(
                    "{} mide {} pero su instrumento «{}» mide {}",
                    s.tag,
                    s.kind.label().to_lowercase(),
                    t.name,
                    t.variable.label().to_lowercase()
                )));
            }
        }
        Ok(())
    }

    fn port(&self, c: &Connection, r: &PortRef) -> Result<&Port, ProjectError> {
        self.equipment(&r.element_id)
            .and_then(|e| e.ports.iter().find(|p| p.id == r.port_id))
            .ok_or_else(|| ProjectError::UnknownPort {
                connection: c.id.clone(),
                element: r.element_id.clone(),
                port: r.port_id.clone(),
            })
    }
}

impl Project {
    /// Parámetros de un nodo: lo que nombra existe y los números tienen sentido.
    fn validate_params(&self, step: &crate::sequence::Step) -> Result<(), ProjectError> {
        let p = &step.params;
        let owner = step.label.as_str();
        let missing = |id: &crate::ElementId| ProjectError::UnknownReference {
            owner: owner.into(),
            id: id.clone(),
        };
        let inv = &self.inventory;
        if let Some(m) = &p.material_id
            && inv.material(m).is_none()
        {
            return Err(missing(m));
        }
        if let Some(s) = &p.supplier_id
            && inv.supplier(s).is_none()
        {
            return Err(missing(s));
        }
        if let Some(r) = &p.recipe_id
            && self.recipe(r).is_none()
        {
            return Err(missing(r));
        }
        if let Some(c) = &p.call
            && self.sequence(c).is_none()
        {
            return Err(missing(c));
        }
        if let Some(e) = &p.resource {
            self.require_equipment(owner, e)?;
        }
        let bad_number = !(p.quantity.is_finite() && p.quantity >= 0.0)
            || !(p.interval_s.is_finite() && p.interval_s >= 0.0)
            || p.chance.is_some_and(|c| !(0.0..=1.0).contains(&c))
            || p.duration.is_some_and(|d| !d.is_valid());
        if bad_number {
            return Err(ProjectError::InvalidStep(step.label.clone()));
        }
        Ok(())
    }
}
