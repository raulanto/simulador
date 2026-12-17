//! El proyecto de proceso y su validación.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::connection::{Connection, Port, PortRef};
use crate::equipment::Equipment;
use crate::error::ProjectError;
use crate::id::ElementId;
use crate::sensor::Sensor;

/// Versión del esquema que entiende este código.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Mode {
    /// Los valores salen del motor de simulación.
    #[default]
    Test,
    /// Los valores saldrían de un driver de hardware (fase 1: no hay).
    Real,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub schema: u32,
    pub name: String,
    pub mode: Mode,
    pub equipment: Vec<Equipment>,
    pub sensors: Vec<Sensor>,
    pub connections: Vec<Connection>,
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            name: name.into(),
            mode: Mode::Test,
            equipment: Vec::new(),
            sensors: Vec::new(),
            connections: Vec::new(),
        }
    }

    pub fn equipment(&self, id: &ElementId) -> Option<&Equipment> {
        self.equipment.iter().find(|e| &e.id == id)
    }

    pub fn equipment_mut(&mut self, id: &ElementId) -> Option<&mut Equipment> {
        self.equipment.iter_mut().find(|e| &e.id == id)
    }

    pub fn sensor(&self, id: &ElementId) -> Option<&Sensor> {
        self.sensors.iter().find(|s| &s.id == id)
    }

    /// Comprueba la coherencia interna del proyecto.
    pub fn validate(&self) -> Result<(), ProjectError> {
        if self.schema != SCHEMA_VERSION {
            return Err(ProjectError::Schema {
                found: self.schema,
                expected: SCHEMA_VERSION,
            });
        }
        self.validate_unique()?;
        for e in &self.equipment {
            if !(e.size.width > 0.0 && e.size.height > 0.0) {
                return Err(ProjectError::InvalidSize(e.id.clone()));
            }
        }
        for s in &self.sensors {
            self.validate_sensor(s)?;
        }
        for c in &self.connections {
            if !self.port(c, &c.from)?.can_feed(self.port(c, &c.to)?) {
                return Err(ProjectError::IncompatiblePorts(c.id.clone()));
            }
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
            .chain(self.connections.iter().map(|c| (&c.id, None)));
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

    fn validate_sensor(&self, s: &Sensor) -> Result<(), ProjectError> {
        if self.equipment(&s.equipment_id).is_none() {
            return Err(ProjectError::UnknownEquipment {
                sensor: s.id.clone(),
                equipment: s.equipment_id.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{project, sensor};
    use crate::units::{Range, Unit};

    #[test]
    fn valid_project_passes() {
        assert_eq!(project().validate(), Ok(()));
    }

    #[test]
    fn duplicate_id_and_tag_are_rejected() {
        let mut p = project();
        p.sensors.push(sensor("tk-101", "tk-101"));
        assert!(matches!(p.validate(), Err(ProjectError::DuplicateId(_))));

        let mut p = project();
        let mut s = sensor("tt-102", "tk-101");
        s.tag = "TT-101".into();
        p.sensors.push(s);
        assert!(matches!(p.validate(), Err(ProjectError::DuplicateTag(_))));
    }

    #[test]
    fn sensor_must_be_mounted_on_existing_equipment() {
        let mut p = project();
        p.sensors[0].equipment_id = ElementId::new("fantasma");
        assert!(matches!(
            p.validate(),
            Err(ProjectError::UnknownEquipment { .. })
        ));
    }

    #[test]
    fn sensor_unit_must_match_kind() {
        let mut p = project();
        p.sensors[0].unit = Unit::Pascal;
        assert!(matches!(p.validate(), Err(ProjectError::WrongUnit { .. })));
    }

    #[test]
    fn sensor_with_inverted_range_is_invalid() {
        let mut p = project();
        p.sensors[0].range = Range {
            min: 10.0,
            max: 5.0,
        };
        assert!(matches!(p.validate(), Err(ProjectError::InvalidSensor(_))));
    }

    #[test]
    fn connection_needs_existing_ports_of_compatible_kind() {
        let mut p = project();
        p.connections[0].to.port_id = "nada".into();
        assert!(matches!(
            p.validate(),
            Err(ProjectError::UnknownPort { .. })
        ));

        let mut p = project();
        let c = &mut p.connections[0];
        std::mem::swap(&mut c.from, &mut c.to);
        assert!(matches!(
            p.validate(),
            Err(ProjectError::IncompatiblePorts(_))
        ));
    }

    #[test]
    fn future_schema_is_rejected() {
        let mut p = project();
        p.schema = SCHEMA_VERSION + 1;
        assert!(matches!(p.validate(), Err(ProjectError::Schema { .. })));
    }

    #[test]
    fn project_serializes_and_back() {
        let p = project();
        let json = serde_json::to_string(&p).unwrap_or_default();
        let back: Result<Project, _> = serde_json::from_str(&json);
        assert_eq!(back.ok(), Some(p));
    }
}
