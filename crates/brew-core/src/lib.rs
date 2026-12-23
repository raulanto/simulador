//! Dominio de la planta cervecera. Sin dependencias de interfaz.

pub mod alert;
pub mod auth;
pub mod catalog;
pub mod command;
pub mod condition;
pub mod connection;
pub mod console;
pub mod cost;
pub mod drawing;
pub mod edit;
pub mod electrical;
pub mod equipment;
pub mod error;
pub mod event;
pub mod experiment;
pub mod formula;
pub mod history;
pub mod id;
pub mod interlock;
pub mod kpi;
pub mod layout;
pub mod log;
pub mod manufacturing;
pub mod materials;
pub mod module;
pub mod modules;
pub mod packaging;
pub mod piping;
pub mod plant;
pub mod production;
pub mod project;
pub mod readings;
pub mod sensor;
pub mod sequence;
pub mod settings;
pub mod setup;
pub mod stage;
pub mod stats;
pub mod style;
pub mod supply;
pub mod transport;
pub mod units;

#[cfg(test)]
mod test_support;

pub use alert::{Alert, AlertBook, AlertState};
pub use auth::{Permission, Role, User};
pub use catalog::{ComponentType, InstrumentType};
pub use command::{Command, CommandError, EditCommand};
pub use condition::Condition;
pub use connection::{Connection, Port, PortDirection, PortKind, PortRef};
pub use edit::History;
pub use equipment::{ClassGroup, Equipment, EquipmentClass, EquipmentKind, EquipmentState};
pub use error::ProjectError;
pub use event::{Event, EventKind, SafetyEvent, Severity, UserId};
pub use id::ElementId;
pub use interlock::{
    BadSignal, Bypass, Combine, Interlock, InterlockCommand, InterlockStatus, TripAction,
};
pub use kpi::Kpis;
pub use layout::{CATALOG, CatalogEntry, Grid, Measurement, measure};
pub use log::Log;
pub use materials::{
    Inventory, InventoryCommand, Lot, LotStatus, Material, MaterialKind, Movement, MovementKind,
};
pub use module::{Brewing, ProcessModule};
pub use plant::{PLANT_SOURCE, Plant};
pub use production::{Batch, BatchCommand, BatchStatus, Recipe, RecipeLine};
pub use project::{Mode, Project, SCHEMA_VERSION};
pub use readings::Readings;
pub use sensor::{
    Alarm, AlarmMode, BubbleLine, BubbleShape, Calibration, Diagnosis, Limit, Location, Ne107,
    PipeMount, Priority, Sensor, SensorFault, SensorKind, SensorSim,
};
pub use sequence::{
    Attribute, DiagramPoint, Disposal, Distribution, Entity, Next, NodeStats, OnFail, Rng,
    RunStatus, Sequence, SequenceRun, Step, StepAction, StepKind, StepMark, StepParams, Token,
};
pub use settings::{PickPolicy, Settings};
pub use stage::{Stage, StageDef, StageRule, brewing_stages};
pub use style::{Color, Constraints, Line, Pin, PipeStyle, Shape, Style};
pub use units::{DisplayUnit, PositionMm, Range, SizeMm, Unit, UnitContext};
