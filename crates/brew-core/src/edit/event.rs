//! El evento que deja cada cambio del plano.

use super::Edit;
use crate::event::{EventKind, PipingEvent, SafetyEvent};
use crate::id::ElementId;

impl Edit {
    /// Origen y tipo del evento que deja este cambio.
    pub fn event(&self) -> (ElementId, EventKind) {
        match self {
            Self::Add(p) => (
                p.equipment.id.clone(),
                EventKind::EquipmentAdded {
                    tag: p.equipment.tag.clone(),
                },
            ),
            Self::Remove(p) => (
                p.equipment.id.clone(),
                EventKind::EquipmentRemoved {
                    tag: p.equipment.tag.clone(),
                },
            ),
            Self::Move { id, from, to } => (
                id.clone(),
                EventKind::EquipmentMoved {
                    from: *from,
                    to: *to,
                },
            ),
            Self::Resize { id, from, to } => (
                id.clone(),
                EventKind::EquipmentResized {
                    from: *from,
                    to: *to,
                },
            ),
            Self::Frame { id, to, .. } => (
                id.clone(),
                EventKind::EquipmentFramed {
                    position: to.0,
                    size: to.1,
                },
            ),
            Self::Connect { connection: c, .. } => (
                c.id.clone(),
                EventKind::Connected {
                    from: c.from.clone(),
                    to: c.to.clone(),
                },
            ),
            Self::Disconnect { connection: c, .. } => (
                c.id.clone(),
                EventKind::Disconnected {
                    from: c.from.clone(),
                    to: c.to.clone(),
                },
            ),
            Self::Sequence { before, after, .. } => {
                let s = after.as_ref().or(before.as_ref());
                let id = s.map_or_else(|| ElementId::new("secuencia"), |s| s.id.clone());
                let name = s.map_or_else(String::new, |s| s.name.clone());
                match after {
                    Some(_) => (id, EventKind::SequenceSaved { name }),
                    None => (id, EventKind::SequenceRemoved { name }),
                }
            }
            Self::Style { id, .. } => (id.clone(), EventKind::StyleChanged),
            Self::Sensor { from, to } if from.alarms != to.alarms => (
                to.id.clone(),
                EventKind::Safety(SafetyEvent::AlarmsChanged {
                    tag: to.tag.clone(),
                    count: to.alarms.len(),
                }),
            ),
            Self::Sensor { to, .. } => (
                to.id.clone(),
                EventKind::SensorChanged {
                    tag: to.tag.clone(),
                },
            ),
            Self::Interlock { from, to, .. } => match (from, to) {
                (_, Some(i)) => (
                    i.equipment_id.clone(),
                    EventKind::Safety(SafetyEvent::InterlockSaved {
                        description: i.description.clone(),
                    }),
                ),
                (Some(i), None) => (
                    i.equipment_id.clone(),
                    EventKind::Safety(SafetyEvent::InterlockRemoved {
                        description: i.description.clone(),
                    }),
                ),
                (None, None) => (ElementId::new("plano"), EventKind::Restacked),
            },
            Self::Power { id, from, to } => (
                id.clone(),
                EventKind::PowerChanged {
                    from: *from,
                    to: *to,
                },
            ),
            Self::Rename { id, from, to } => (
                id.clone(),
                EventKind::Renamed {
                    from: from.clone(),
                    to: to.clone(),
                },
            ),
            Self::Constraints { id, .. } => (id.clone(), EventKind::ConstraintsChanged),
            Self::Ports { id, .. } => (id.clone(), EventKind::PortsChanged),
            Self::Anchor { id, to, .. } => (id.clone(), EventKind::Anchored { host: to.clone() }),
            Self::PipeStyle { id, .. } => (id.clone(), EventKind::PipeStyleChanged),
            Self::Restack { .. } => (ElementId::new("plano"), EventKind::Restacked),
            Self::Info { to, .. } => (
                ElementId::new("proyecto"),
                EventKind::ProjectInfoChanged { name: to.0.clone() },
            ),
            Self::Component { from, to, .. } => match (from, to) {
                (_, Some(t)) => (
                    t.id.clone(),
                    EventKind::ComponentTypeSaved {
                        name: t.name.clone(),
                    },
                ),
                (Some(f), None) => (
                    f.id.clone(),
                    EventKind::ComponentTypeRemoved {
                        name: f.name.clone(),
                    },
                ),
                (None, None) => (ElementId::new("catalogo"), EventKind::Restacked),
            },
            Self::Instrument { from, to, .. } => match (from, to) {
                (_, Some(t)) => (
                    t.id.clone(),
                    EventKind::InstrumentTypeSaved {
                        name: t.name.clone(),
                    },
                ),
                (Some(f), None) => (
                    f.id.clone(),
                    EventKind::InstrumentTypeRemoved {
                        name: f.name.clone(),
                    },
                ),
                (None, None) => (ElementId::new("catalogo"), EventKind::Restacked),
            },
            Self::PipeSpec { id, to, .. } => (
                id.clone(),
                EventKind::Piping(PipingEvent::SpecChanged {
                    designation: to
                        .as_ref()
                        .map_or_else(|| "sin especificación".into(), |s| s.short()),
                }),
            ),
            Self::PipeClass { from, to, .. } => match (from, to) {
                (_, Some(c)) => (
                    c.id.clone(),
                    EventKind::Piping(PipingEvent::ClassSaved {
                        code: c.code.clone(),
                    }),
                ),
                (Some(c), None) => (
                    c.id.clone(),
                    EventKind::Piping(PipingEvent::ClassRemoved {
                        code: c.code.clone(),
                    }),
                ),
                (None, None) => (ElementId::new("catalogo"), EventKind::Restacked),
            },
            Self::Warehouse { from, to, .. } => match (from, to) {
                (_, Some(w)) => (
                    w.id.clone(),
                    EventKind::WarehouseSaved {
                        code: w.code.clone(),
                    },
                ),
                (Some(w), None) => (
                    w.id.clone(),
                    EventKind::WarehouseRemoved {
                        code: w.code.clone(),
                    },
                ),
                (None, None) => (ElementId::new("almacen"), EventKind::Restacked),
            },
            Self::MaterialClass { from, to, .. } => match (from, to) {
                (_, Some(c)) => (
                    c.id.clone(),
                    EventKind::MaterialClassSaved {
                        code: c.code.clone(),
                    },
                ),
                (Some(c), None) => (
                    c.id.clone(),
                    EventKind::MaterialClassRemoved {
                        code: c.code.clone(),
                    },
                ),
                (None, None) => (ElementId::new("clases"), EventKind::Restacked),
            },
            Self::ClassOf { material, to, .. } => (
                material.clone(),
                EventKind::MaterialClassAssigned { class: to.clone() },
            ),
            Self::Costs { .. } => (ElementId::new("costos"), EventKind::CostsChanged),
            Self::Manufacturing { .. } => (
                ElementId::new("mantenimiento"),
                EventKind::Manufacturing(crate::event::ManufacturingEvent::Saved),
            ),
            Self::Packaging { .. } => (
                ElementId::new("envasado"),
                EventKind::Packaging(crate::event::PackagingEvent::Saved),
            ),
            Self::Supply { .. } => (
                ElementId::new("compras"),
                EventKind::Supply(crate::event::SupplyEvent::Saved),
            ),
            Self::Transport { .. } => (
                ElementId::new("transporte"),
                EventKind::Transport(crate::event::TransportEvent::Saved),
            ),
            Self::Modules { from, to } => (
                ElementId::new("modulos"),
                EventKind::ModulesChanged {
                    label: crate::modules::describe_change(from.as_ref(), to.as_ref()),
                },
            ),
            Self::Formulas { label, .. } => (
                ElementId::new("formulas"),
                EventKind::FormulasChanged {
                    label: label.clone(),
                },
            ),
            Self::Experiments { label, .. } => (
                ElementId::new("experimentos"),
                EventKind::ExperimentsChanged {
                    label: label.clone(),
                },
            ),
            Self::Electrical { label, .. } => (
                ElementId::new("electrico"),
                EventKind::ElectricalChanged {
                    label: label.clone(),
                },
            ),
            Self::Drawing { label, .. } => (
                ElementId::new("plano"),
                EventKind::DrawingChanged {
                    label: label.clone(),
                },
            ),
            Self::Stages { to, .. } => (
                ElementId::new("etapas"),
                EventKind::StagesChanged {
                    codes: to.0.iter().map(|d| d.code.clone()).collect(),
                },
            ),
            Self::Mount { from, to, .. } => match (from, to) {
                (_, Some(s)) => (
                    s.id.clone(),
                    EventKind::SensorMounted {
                        tag: s.tag.clone(),
                        on: s
                            .pipe
                            .as_ref()
                            .map_or(s.equipment_id.0.clone(), |m| m.connection_id.0.clone()),
                    },
                ),
                (Some(s), None) => (
                    s.id.clone(),
                    EventKind::SensorUnmounted { tag: s.tag.clone() },
                ),
                (None, None) => (ElementId::new("plano"), EventKind::Restacked),
            },
            // Un lote de un solo cambio se registra como ese cambio.
            Self::Batch { edits, .. } if edits.len() == 1 => edits[0].event(),
            Self::Batch { label, edits } => (
                edits
                    .first()
                    .map_or_else(|| ElementId::new("plano"), |e| e.event().0),
                EventKind::Grouped {
                    label: label.clone(),
                    count: edits.len(),
                },
            ),
        }
    }
}
