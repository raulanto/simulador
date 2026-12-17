//! Dominio de la planta cervecera. Sin dependencias de interfaz.

pub mod command;
pub mod connection;
pub mod equipment;
pub mod error;
pub mod event;
pub mod id;
pub mod log;
pub mod plant;
pub mod project;
pub mod sensor;
pub mod stage;
pub mod units;

#[cfg(test)]
mod test_support;

pub use command::{Command, CommandError};
pub use connection::{Connection, Port, PortDirection, PortKind, PortRef};
pub use equipment::{Equipment, EquipmentKind, EquipmentState};
pub use error::ProjectError;
pub use event::{Event, EventKind, Severity, UserId};
pub use id::ElementId;
pub use log::Log;
pub use plant::{PLANT_SOURCE, Plant};
pub use project::{Mode, Project, SCHEMA_VERSION};
pub use sensor::{Comparison, Sensor, SensorKind, Threshold};
pub use stage::Stage;
pub use units::{PositionMm, Range, SizeMm, Unit};
