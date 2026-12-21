//! Recorridos de fluido sobre las conexiones del plano: de dónde saca una bomba y adónde manda.

use brew_core::{ElementId, EquipmentKind, EquipmentState, Project};

/// Caudal de una bomba y de la toma de agua, en L/s.
pub const PUMP_LPS: f64 = 0.15;
pub const SUPPLY_LPS: f64 = 0.2;

pub fn holds_liquid(kind: EquipmentKind) -> bool {
    matches!(
        kind,
        EquipmentKind::Tank | EquipmentKind::Fermenter | EquipmentKind::BrightTank
    )
}

fn running(project: &Project, id: &ElementId) -> bool {
    project
        .equipment(id)
        .is_some_and(|e| e.state == EquipmentState::On)
}

fn kind(project: &Project, id: &ElementId) -> Option<EquipmentKind> {
    project.equipment(id).map(|e| e.kind)
}

/// Un recorrido aguas abajo: el recipiente de destino, su puerto y si pasó por un intercambiador.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub to: ElementId,
    pub port: String,
    pub through_hx: Option<ElementId>,
}

/// Sigue la tubería desde `from` hasta el primer recipiente, pasando por válvulas abiertas,
/// intercambiadores y bombas. `None` si una válvula está cerrada o la tubería termina.
pub fn downstream(project: &Project, from: &ElementId) -> Option<Path> {
    let mut at = from.clone();
    let mut through_hx = None;
    // Tope por si el plano tiene un ciclo sin recipientes.
    for _ in 0..project.equipment.len() {
        let c = project
            .connections
            .iter()
            .find(|c| c.from.element_id == at)?;
        let next = c.to.element_id.clone();
        match kind(project, &next)? {
            k if holds_liquid(k) => {
                return Some(Path {
                    to: next,
                    port: c.to.port_id.clone(),
                    through_hx,
                });
            }
            EquipmentKind::Valve if !running(project, &next) => return None,
            EquipmentKind::HeatExchanger => through_hx = Some(next.clone()),
            _ => {}
        }
        at = next;
    }
    None
}

/// El recipiente del que aspira una bomba, siguiendo válvulas abiertas aguas arriba.
pub fn upstream(project: &Project, pump: &ElementId) -> Option<ElementId> {
    let mut at = pump.clone();
    for _ in 0..project.equipment.len() {
        let c = project.connections.iter().find(|c| c.to.element_id == at)?;
        let prev = c.from.element_id.clone();
        match kind(project, &prev)? {
            k if holds_liquid(k) => return Some(prev),
            EquipmentKind::Valve if !running(project, &prev) => return None,
            _ => {}
        }
        at = prev;
    }
    None
}

/// Una válvula abierta sin nada aguas arriba es una toma (agua de red o CO₂).
pub fn is_supply(project: &Project, valve: &ElementId) -> bool {
    kind(project, valve) == Some(EquipmentKind::Valve)
        && running(project, valve)
        && !project
            .connections
            .iter()
            .any(|c| &c.to.element_id == valve)
}

/// Si al recipiente le llega glicol: una válvula abierta en su `glycol_in` alimentada por un
/// enfriador encendido.
pub fn glycol_cooled(project: &Project, vessel: &ElementId) -> bool {
    project
        .connections
        .iter()
        .filter(|c| &c.to.element_id == vessel && c.to.port_id.starts_with("glycol"))
        .any(|c| {
            let v = &c.from.element_id;
            let fed = |id: &ElementId| {
                kind(project, id) == Some(EquipmentKind::Chiller) && running(project, id)
            };
            fed(v)
                || (running(project, v)
                    && project
                        .connections
                        .iter()
                        .any(|up| &up.to.element_id == v && fed(&up.from.element_id)))
        })
}

/// Las tuberías que recorre lo que mueve una bomba o una toma, desde el recipiente de origen
/// hasta el de destino, y si ya pasó por un intercambiador.
pub fn route(project: &Project, start: &ElementId) -> Vec<(ElementId, bool)> {
    let mut back: Vec<(ElementId, bool)> = suction(project, start)
        .into_iter()
        .map(|id| (id, false))
        .collect();
    let (mut at, mut cooled) = (start.clone(), false);
    for _ in 0..project.equipment.len() {
        let Some(c) = project.connections.iter().find(|c| c.from.element_id == at) else {
            break;
        };
        back.push((c.id.clone(), cooled));
        at = c.to.element_id.clone();
        match kind(project, &at) {
            Some(k) if holds_liquid(k) => break,
            Some(EquipmentKind::HeatExchanger) => cooled = true,
            None => break,
            _ => {}
        }
    }
    back
}

/// Las tuberías de la succión: del recipiente de origen hasta `start`, en el sentido del flujo.
pub fn suction(project: &Project, start: &ElementId) -> Vec<ElementId> {
    let mut back = Vec::new();
    let mut at = start.clone();
    for _ in 0..project.equipment.len() {
        let Some(c) = project.connections.iter().find(|c| c.to.element_id == at) else {
            break;
        };
        back.push(c.id.clone());
        at = c.from.element_id.clone();
        if kind(project, &at).is_some_and(holds_liquid) {
            break;
        }
    }
    back.reverse();
    back
}
