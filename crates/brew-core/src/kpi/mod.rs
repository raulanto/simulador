//! KPIs del lote, calculados a partir de los eventos y los movimientos de material.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::equipment::EquipmentState;
use crate::event::{Event, EventKind};
use crate::id::ElementId;
use crate::materials::{Inventory, MaterialKind, MovementKind};
use crate::production::Recipe;
use crate::project::Project;
use crate::stage::Stage;

/// Puntos de densidad por kg de malta en 1 L con extracción total (≈ 37 ppg).
pub const MALT_POTENTIAL: f64 = 309.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageTime {
    pub stage: Stage,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialUse {
    pub material_id: ElementId,
    pub planned: f64,
    pub used: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Availability {
    pub equipment_id: ElementId,
    /// Fracción del tiempo sin falla, de 0 a 1.
    pub ratio: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kpis {
    pub stage_times: Vec<StageTime>,
    pub expected_l: f64,
    pub liters: Option<f64>,
    /// Litros obtenidos contra esperados, en %.
    pub yield_pct: Option<f64>,
    /// Aproximada: puntos de densidad del mosto contra el potencial de la malta, en %.
    pub mash_efficiency_pct: Option<f64>,
    /// Resistencias y bombas: potencia por tiempo encendidas.
    pub energy_kwh: f64,
    pub materials: Vec<MaterialUse>,
    pub alerts: usize,
    pub availability: Vec<Availability>,
    /// Tiempo encendido y arranques de cada equipo en el lote, para costear (ADR 0011).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_time: Vec<OnTime>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnTime {
    pub equipment_id: ElementId,
    pub seconds: f64,
    pub starts: u32,
}

/// Lo que se mide del lote.
pub struct KpiInput<'a> {
    pub project: &'a Project,
    pub inventory: &'a Inventory,
    pub recipe: Option<&'a Recipe>,
    pub batch_id: &'a ElementId,
    /// Eventos del lote, en orden.
    pub events: &'a [Event],
    pub start_s: f64,
    pub end_s: f64,
    pub liters: Option<f64>,
    pub og_density: Option<f64>,
}

pub fn compute(i: &KpiInput) -> Kpis {
    let span = (i.end_s - i.start_s).max(0.0);
    let materials = materials(i);
    let malt_kg: f64 = materials
        .iter()
        .filter(|u| {
            i.inventory
                .material(&u.material_id)
                .is_some_and(|m| m.kind == MaterialKind::Malt)
        })
        .map(|u| u.used)
        .sum();
    let expected_l = i.recipe.map_or(0.0, |r| r.volume_l);
    let efficiency = match (i.og_density, i.liters) {
        (Some(og), Some(l)) if malt_kg > 0.0 => {
            Some((og - 1000.0).max(0.0) * l / (malt_kg * MALT_POTENTIAL) * 100.0)
        }
        _ => None,
    };
    Kpis {
        stage_times: stage_times(i),
        expected_l,
        liters: i.liters,
        yield_pct: i
            .liters
            .filter(|_| expected_l > 0.0)
            .map(|l| l / expected_l * 100.0),
        mash_efficiency_pct: efficiency,
        energy_kwh: energy_kwh(i),
        materials,
        alerts: i
            .events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::AlertRaised { .. }))
            .count(),
        availability: availability(i, span),
        on_time: on_time(i),
    }
}

fn stage_times(i: &KpiInput) -> Vec<StageTime> {
    let mut times: Vec<StageTime> = Vec::new();
    let mut add = |stage: Stage, s: f64| match times.iter_mut().find(|t| t.stage == stage) {
        Some(t) => t.seconds += s,
        None => times.push(StageTime { stage, seconds: s }),
    };
    let mut current: Option<(Stage, f64)> = None;
    for e in i.events {
        if let EventKind::StageChanged { from, to, .. } = e.kind {
            let (stage, since) = current.unwrap_or((from, i.start_s));
            add(stage, e.sim_time_s - since);
            current = Some((to, e.sim_time_s));
        }
    }
    if let Some((stage, since)) = current {
        add(stage, i.end_s - since);
    }
    times
}

/// Intervalos de encendido (o de falla) por equipo, cerrados al final.
fn intervals(
    i: &KpiInput,
    starts: impl Fn(&EventKind) -> Option<bool>,
) -> BTreeMap<ElementId, f64> {
    let mut open: BTreeMap<ElementId, f64> = BTreeMap::new();
    let mut total: BTreeMap<ElementId, f64> = BTreeMap::new();
    for e in i.events {
        match starts(&e.kind) {
            Some(true) => {
                open.entry(e.source_id.clone()).or_insert(e.sim_time_s);
            }
            Some(false) => {
                if let Some(t) = open.remove(&e.source_id) {
                    *total.entry(e.source_id.clone()).or_default() += e.sim_time_s - t;
                }
            }
            None => {}
        }
    }
    for (id, t) in open {
        *total.entry(id).or_default() += i.end_s - t;
    }
    total
}

fn energy_kwh(i: &KpiInput) -> f64 {
    let on = intervals(i, |k| match k {
        EventKind::EquipmentStateChanged {
            to: EquipmentState::On,
            ..
        } => Some(true),
        EventKind::EquipmentStateChanged {
            from: EquipmentState::On,
            ..
        } => Some(false),
        _ => None,
    });
    on.iter()
        .filter_map(|(id, s)| Some(i.project.equipment(id)?.power_w? * s))
        .sum::<f64>()
        / 3.6e6
}

fn on_time(i: &KpiInput) -> Vec<OnTime> {
    let on = intervals(i, |k| match k {
        EventKind::EquipmentStateChanged {
            to: EquipmentState::On,
            ..
        } => Some(true),
        EventKind::EquipmentStateChanged {
            from: EquipmentState::On,
            ..
        } => Some(false),
        _ => None,
    });
    let mut starts: BTreeMap<&ElementId, u32> = BTreeMap::new();
    for e in i.events {
        if matches!(
            e.kind,
            EventKind::EquipmentStateChanged {
                to: EquipmentState::On,
                ..
            }
        ) {
            *starts.entry(&e.source_id).or_default() += 1;
        }
    }
    on.iter()
        .map(|(id, s)| OnTime {
            equipment_id: id.clone(),
            seconds: *s,
            starts: starts.get(id).copied().unwrap_or(0),
        })
        .collect()
}

fn availability(i: &KpiInput, span: f64) -> Vec<Availability> {
    let down = intervals(i, |k| match k {
        EventKind::FaultInjected
        | EventKind::EquipmentStateChanged {
            to: EquipmentState::Fault,
            ..
        } => Some(true),
        EventKind::FaultReset
        | EventKind::EquipmentStateChanged {
            from: EquipmentState::Fault,
            ..
        } => Some(false),
        _ => None,
    });
    i.project
        .equipment
        .iter()
        .map(|e| {
            let lost = down.get(&e.id).copied().unwrap_or(0.0);
            let ratio = if span > 0.0 {
                (1.0 - lost / span).clamp(0.0, 1.0)
            } else {
                1.0
            };
            Availability {
                equipment_id: e.id.clone(),
                ratio,
            }
        })
        .collect()
}

/// Consumo real contra la receta, por material.
fn materials(i: &KpiInput) -> Vec<MaterialUse> {
    let mut out: Vec<MaterialUse> = Vec::new();
    for line in i.recipe.map(|r| r.lines.as_slice()).unwrap_or(&[]) {
        match out.iter_mut().find(|u| u.material_id == line.material_id) {
            Some(u) => u.planned += line.quantity,
            None => out.push(MaterialUse {
                material_id: line.material_id.clone(),
                planned: line.quantity,
                used: 0.0,
            }),
        }
    }
    for m in i.inventory.movements() {
        if m.kind != MovementKind::Consumption || m.batch_id.as_ref() != Some(i.batch_id) {
            continue;
        }
        let Some(material) = i.inventory.lot(&m.lot_id).map(|l| l.material_id.clone()) else {
            continue;
        };
        match out.iter_mut().find(|u| u.material_id == material) {
            Some(u) => u.used += m.quantity,
            None => out.push(MaterialUse {
                material_id: material,
                planned: 0.0,
                used: m.quantity,
            }),
        }
    }
    out
}
