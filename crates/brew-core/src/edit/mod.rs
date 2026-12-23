//! Cambios reversibles del plano. Cada comando de edición se convierte en un `Edit`,
//! que sabe aplicarse, invertirse y describirse como evento.

mod anchor;
mod apply;
mod drawing;
mod electrical;
mod event;
mod experiment;
mod formula;
mod history;
mod join;
mod material_class;
mod params;
mod piping;
mod place;
mod plan;
mod ports;
mod rules;
mod sensor;
mod stages;
mod style;
mod warehouse;

pub use history::History;
pub(crate) use plan::plan;

use crate::connection::Connection;
use crate::equipment::Equipment;
use crate::id::ElementId;
use crate::sensor::Sensor;
use crate::sequence::Sequence;
use crate::style::{Constraints, PipeStyle, Style};
use crate::units::{PositionMm, SizeMm};

/// Un equipo con lo que cuelga de él, y dónde estaba cada cosa, para poder restituirlo igual.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub index: usize,
    pub equipment: Equipment,
    pub sensors: Vec<(usize, Sensor)>,
    pub connections: Vec<(usize, Connection)>,
}

/// Posición y tamaño de un equipo, en mm.
pub type Frame = (PositionMm, SizeMm);

#[derive(Debug, Clone, PartialEq)]
pub enum Edit {
    Add(Placed),
    Remove(Placed),
    Move {
        id: ElementId,
        from: PositionMm,
        to: PositionMm,
    },
    Resize {
        id: ElementId,
        from: SizeMm,
        to: SizeMm,
    },
    Frame {
        id: ElementId,
        from: Frame,
        to: Frame,
    },
    Connect {
        index: usize,
        connection: Connection,
    },
    Disconnect {
        index: usize,
        connection: Connection,
    },
    /// Crear (`before` vacío), reemplazar o borrar (`after` vacío) una secuencia.
    Sequence {
        index: usize,
        before: Option<Sequence>,
        after: Option<Sequence>,
    },
    Style {
        id: ElementId,
        from: Box<Style>,
        to: Box<Style>,
    },
    Rename {
        id: ElementId,
        from: String,
        to: String,
    },
    Ports {
        id: ElementId,
        from: Vec<crate::connection::Port>,
        to: Vec<crate::connection::Port>,
    },
    /// Recipiente donde va anclado (`Equipment::mounted_on`).
    Anchor {
        id: ElementId,
        from: Option<ElementId>,
        to: Option<ElementId>,
    },
    Constraints {
        id: ElementId,
        from: Option<Constraints>,
        to: Option<Constraints>,
    },
    PipeStyle {
        id: ElementId,
        from: PipeStyle,
        to: PipeStyle,
    },
    /// Parámetros de un sensor (el id no cambia).
    Sensor {
        from: Box<Sensor>,
        to: Box<Sensor>,
    },
    Power {
        id: ElementId,
        from: Option<f64>,
        to: Option<f64>,
    },
    /// Crear (`from` vacío), reemplazar o borrar (`to` vacío) un tipo del catálogo.
    Component {
        index: usize,
        from: Option<Box<crate::catalog::ComponentType>>,
        to: Option<Box<crate::catalog::ComponentType>>,
    },
    /// Crear (`from` vacío), reemplazar o borrar (`to` vacío) un tipo de instrumento.
    Instrument {
        index: usize,
        from: Option<Box<crate::catalog::InstrumentType>>,
        to: Option<Box<crate::catalog::InstrumentType>>,
    },
    /// Crear (`from` vacío), reemplazar o borrar (`to` vacío) un interbloqueo.
    Interlock {
        index: usize,
        from: Option<Box<crate::interlock::Interlock>>,
        to: Option<Box<crate::interlock::Interlock>>,
    },
    /// Especificación de una línea (`None`: sin especificación).
    PipeSpec {
        id: ElementId,
        from: Option<Box<crate::piping::PipeSpec>>,
        to: Option<Box<crate::piping::PipeSpec>>,
    },
    /// Crear (`from` vacío), reemplazar o borrar (`to` vacío) una clase de tubería.
    PipeClass {
        index: usize,
        from: Option<Box<crate::piping::PipeClass>>,
        to: Option<Box<crate::piping::PipeClass>>,
    },
    /// Crear (`from` vacío), reemplazar o borrar (`to` vacío) un almacén con sus ubicaciones.
    Warehouse {
        index: usize,
        from: Option<Box<crate::materials::Warehouse>>,
        to: Option<Box<crate::materials::Warehouse>>,
    },
    /// Crear, reemplazar o borrar una clase de material.
    MaterialClass {
        index: usize,
        from: Option<Box<crate::materials::MaterialClass>>,
        to: Option<Box<crate::materials::MaterialClass>>,
    },
    /// La clase de un material, antes y después.
    ClassOf {
        material: ElementId,
        from: Option<ElementId>,
        to: Option<ElementId>,
    },
    /// La lista de etapas y sus condiciones, antes y después.
    Stages {
        from: Box<(Vec<crate::stage::StageDef>, Vec<crate::stage::StageRule>)>,
        to: Box<(Vec<crate::stage::StageDef>, Vec<crate::stage::StageRule>)>,
    },
    /// El dibujo del P&ID antes y después, con lo que cambió en palabras.
    Drawing {
        label: String,
        from: Box<crate::drawing::Drawing>,
        to: Box<crate::drawing::Drawing>,
    },
    /// Experimentos y corridas antes y después.
    Experiments {
        label: String,
        from: Box<crate::experiment::Experiments>,
        to: Box<crate::experiment::Experiments>,
    },
    /// Configuración de costos antes y después.
    Costs {
        from: Box<crate::cost::CostSettings>,
        to: Box<crate::cost::CostSettings>,
    },
    /// Fallas, mantenimiento y turnos antes y después.
    Manufacturing {
        from: Box<crate::manufacturing::Manufacturing>,
        to: Box<crate::manufacturing::Manufacturing>,
    },
    /// Línea de envasado antes y después.
    Packaging {
        from: Box<crate::packaging::Packaging>,
        to: Box<crate::packaging::Packaging>,
    },
    Supply {
        from: Box<crate::supply::Supply>,
        to: Box<crate::supply::Supply>,
    },
    Transport {
        from: Box<crate::transport::Transport>,
        to: Box<crate::transport::Transport>,
    },
    Modules {
        from: Option<crate::modules::ModuleSet>,
        to: Option<crate::modules::ModuleSet>,
    },
    /// Variables y hojas antes y después.
    Formulas {
        label: String,
        from: Box<crate::formula::Formulas>,
        to: Box<crate::formula::Formulas>,
    },
    /// La capa eléctrica antes y después.
    Electrical {
        label: String,
        from: Box<crate::electrical::Electrical>,
        to: Box<crate::electrical::Electrical>,
    },
    /// Montar (`from` vacío) o quitar (`to` vacío) un sensor, en su posición de la lista.
    Mount {
        index: usize,
        from: Option<Box<Sensor>>,
        to: Option<Box<Sensor>>,
    },
    /// Nombre y configuración del proyecto.
    Info {
        from: Box<(String, crate::settings::Settings)>,
        to: Box<(String, crate::settings::Settings)>,
    },
    /// Orden de los equipos, del fondo al frente.
    Restack {
        from: Vec<ElementId>,
        to: Vec<ElementId>,
    },
    /// Cambios que van juntos; se aplican en orden y se deshacen al revés.
    Batch {
        label: String,
        edits: Vec<Edit>,
    },
}

fn swap<T>(from: T, to: T) -> (T, T) {
    (to, from)
}

impl Edit {
    pub fn inverse(&self) -> Edit {
        match self.clone() {
            Self::Add(p) => Self::Remove(p),
            Self::Remove(p) => Self::Add(p),
            Self::Move { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Move { id, from, to }
            }
            Self::Resize { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Resize { id, from, to }
            }
            Self::Frame { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Frame { id, from, to }
            }
            Self::Connect { index, connection } => Self::Disconnect { index, connection },
            Self::Disconnect { index, connection } => Self::Connect { index, connection },
            Self::Sequence {
                index,
                before,
                after,
            } => Self::Sequence {
                index,
                before: after,
                after: before,
            },
            Self::Style { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Style { id, from, to }
            }
            Self::Sensor { from, to } => Self::Sensor { from: to, to: from },
            Self::Power { id, from, to } => Self::Power {
                id,
                from: to,
                to: from,
            },
            Self::Rename { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Rename { id, from, to }
            }
            Self::Ports { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Ports { id, from, to }
            }
            Self::Anchor { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Anchor { id, from, to }
            }
            Self::Constraints { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::Constraints { id, from, to }
            }
            Self::PipeStyle { id, from, to } => {
                let (from, to) = swap(from, to);
                Self::PipeStyle { id, from, to }
            }
            Self::Restack { from, to } => {
                let (from, to) = swap(from, to);
                Self::Restack { from, to }
            }
            Self::Info { from, to } => Self::Info { from: to, to: from },
            Self::Component { index, from, to } => Self::Component {
                index,
                from: to,
                to: from,
            },
            Self::Instrument { index, from, to } => Self::Instrument {
                index,
                from: to,
                to: from,
            },
            Self::Interlock { index, from, to } => Self::Interlock {
                index,
                from: to,
                to: from,
            },
            Self::PipeSpec { id, from, to } => Self::PipeSpec {
                id,
                from: to,
                to: from,
            },
            Self::PipeClass { index, from, to } => Self::PipeClass {
                index,
                from: to,
                to: from,
            },
            Self::Warehouse { index, from, to } => Self::Warehouse {
                index,
                from: to,
                to: from,
            },
            Self::MaterialClass { index, from, to } => Self::MaterialClass {
                index,
                from: to,
                to: from,
            },
            Self::ClassOf { material, from, to } => Self::ClassOf {
                material,
                from: to,
                to: from,
            },
            Self::Mount { index, from, to } => Self::Mount {
                index,
                from: to,
                to: from,
            },
            Self::Stages { from, to } => Self::Stages { from: to, to: from },
            Self::Drawing { label, from, to } => Self::Drawing {
                label: format!("Deshacer: {label}"),
                from: to,
                to: from,
            },
            Self::Experiments { label, from, to } => Self::Experiments {
                label: format!("Deshacer: {label}"),
                from: to,
                to: from,
            },
            Self::Costs { from, to } => Self::Costs { from: to, to: from },
            Self::Manufacturing { from, to } => Self::Manufacturing { from: to, to: from },
            Self::Packaging { from, to } => Self::Packaging { from: to, to: from },
            Self::Supply { from, to } => Self::Supply { from: to, to: from },
            Self::Transport { from, to } => Self::Transport { from: to, to: from },
            Self::Modules { from, to } => Self::Modules { from: to, to: from },
            Self::Formulas { label, from, to } => Self::Formulas {
                label: format!("Deshacer: {label}"),
                from: to,
                to: from,
            },
            Self::Electrical { label, from, to } => Self::Electrical {
                label: format!("Deshacer: {label}"),
                from: to,
                to: from,
            },
            Self::Batch { label, edits } => Self::Batch {
                label,
                edits: edits.iter().rev().map(Edit::inverse).collect(),
            },
        }
    }
}

pub(crate) fn touches(c: &Connection, id: &ElementId) -> bool {
    &c.from.element_id == id || &c.to.element_id == id
}
