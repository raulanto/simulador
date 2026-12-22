//! Lo que mide una réplica mientras corre: acumula lecturas y energía después del
//! calentamiento y, al terminar, da un valor por variable de respuesta.

use super::{Experiment, ResponseKind};
use crate::equipment::EquipmentState;
use crate::plant::Plant;
use crate::sequence::RunStatus;

#[derive(Debug, Clone, Default)]
struct Acc {
    sum: f64,
    n: u64,
    min: f64,
    max: f64,
    last: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Collector {
    kinds: Vec<ResponseKind>,
    acc: Vec<Acc>,
    energy_j: f64,
    warmup_s: f64,
}

impl Collector {
    pub fn new(exp: &Experiment) -> Self {
        Self {
            kinds: exp.responses.clone(),
            acc: vec![
                Acc {
                    min: f64::INFINITY,
                    max: f64::NEG_INFINITY,
                    ..Acc::default()
                };
                exp.responses.len()
            ],
            energy_j: 0.0,
            warmup_s: exp.warmup_s,
        }
    }

    /// Después de cada paso: `t_s` es el tiempo simulado al terminar el paso.
    pub fn observe(&mut self, plant: &Plant, t_s: f64, dt_s: f64) {
        if t_s <= self.warmup_s {
            return;
        }
        for (k, a) in self.kinds.iter().zip(self.acc.iter_mut()) {
            let Some(v) = k.sensor().and_then(|id| plant.readings().get(id)).copied() else {
                continue;
            };
            a.sum += v;
            a.n += 1;
            a.min = a.min.min(v);
            a.max = a.max.max(v);
            a.last = Some(v);
        }
        self.energy_j += plant
            .project
            .equipment
            .iter()
            .filter(|e| e.state == EquipmentState::On)
            .filter_map(|e| e.power_w)
            .sum::<f64>()
            * dt_s;
    }

    /// Un valor por variable al terminar la réplica.
    pub fn finish(&self, plant: &Plant) -> Vec<Option<f64>> {
        let run = plant.run();
        let stats = self
            .kinds
            .iter()
            .any(|k| matches!(k, ResponseKind::Statistic { .. }))
            .then(|| crate::stats::report(plant, None));
        self.kinds
            .iter()
            .zip(&self.acc)
            .map(|(k, a)| match k {
                ResponseKind::SensorMean { .. } => (a.n > 0).then(|| a.sum / a.n as f64),
                ResponseKind::SensorMin { .. } => (a.n > 0).then_some(a.min),
                ResponseKind::SensorMax { .. } => (a.n > 0).then_some(a.max),
                ResponseKind::SensorFinal { .. } => a.last,
                ResponseKind::EnergyKwh => Some(self.energy_j / 3.6e6),
                ResponseKind::StageReached => plant
                    .project
                    .stage_position(plant.stage)
                    .map(|i| (i + 1) as f64),
                ResponseKind::SequenceFinished => Some(f64::from(u8::from(
                    run.is_some_and(|r| r.status == RunStatus::Finished),
                ))),
                ResponseKind::SequenceTime => run.map(|r| r.time_s),
                ResponseKind::NodeEntered { step } => {
                    run.map(|r| r.stats.get(*step).map_or(0.0, |s| f64::from(s.entered)))
                }
                ResponseKind::NodeBusy { step } => {
                    run.map(|r| r.stats.get(*step).map_or(0.0, |s| s.busy_s))
                }
                ResponseKind::Statistic { key, .. } => stats.as_ref().and_then(|s| s.value(key)),
                ResponseKind::Formula { expr, .. } => plant.evaluate(expr).as_num().ok(),
                ResponseKind::Stock { material_id } => {
                    Some(plant.project.inventory.on_hand_of(material_id))
                }
            })
            .collect()
    }
}
