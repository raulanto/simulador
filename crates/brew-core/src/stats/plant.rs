//! Estado de cada equipo en el tiempo (encendido, apagado, esperando autorización, en falla,
//! bloqueado) con las veces que arrancó, y el nivel de cada material con las veces que bajó del
//! punto de reorden. Lo llena `Plant::tick` al final de cada paso.

use std::collections::BTreeMap;

use super::TimeStat;
use crate::equipment::EquipmentState;
use crate::id::ElementId;
use crate::project::Project;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EquipmentStats {
    /// s en cada estado, en el orden de `EquipmentState::ALL`.
    pub state_s: [f64; 5],
    /// Veces que pasó a encendido.
    pub starts: u32,
    last: Option<EquipmentState>,
}

impl EquipmentStats {
    pub fn total_s(&self) -> f64 {
        self.state_s.iter().sum()
    }

    /// Parte del tiempo en `state`, 0 a 1.
    pub fn share(&self, state: EquipmentState) -> f64 {
        let total = self.total_s();
        if total > 0.0 {
            self.state_s[index(state)] / total
        } else {
            0.0
        }
    }
}

fn index(s: EquipmentState) -> usize {
    EquipmentState::ALL
        .iter()
        .position(|x| *x == s)
        .unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MaterialStats {
    /// Disponible (sin lo apartado) en el tiempo.
    pub level: TimeStat,
    /// Veces que bajó del punto de reorden.
    pub below: u32,
    was_below: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlantStats {
    pub equipment: BTreeMap<ElementId, EquipmentStats>,
    pub materials: BTreeMap<ElementId, MaterialStats>,
    /// Lecturas de cada sensor en el tiempo (para `TAG(…; "promedio")` en las fórmulas).
    pub sensors: BTreeMap<ElementId, TimeStat>,
    /// s medidos desde el inicio o el último reinicio.
    pub time_s: f64,
    /// Energía de los equipos encendidos en Wh, por periodo de tarifa (base, intermedia,
    /// punta; ADR 0011) y la potencia máxima a la vez en W.
    pub energy_wh: [f64; 3],
    pub peak_w: f64,
    /// s desde el arranque, sin reinicios: da la hora del día del periodo.
    clock_s: f64,
    /// Movimientos y lotes vistos la última vez y los niveles que dieron.
    seen: (usize, usize),
    levels: Vec<(ElementId, f64, f64)>,
}

impl PlantStats {
    pub fn observe(&mut self, p: &Project, dt_s: f64) {
        let period = p.costs.energy.period_at(self.clock_s);
        self.clock_s += dt_s;
        self.time_s += dt_s;
        let watts: f64 = p
            .equipment
            .iter()
            .filter(|e| e.state == EquipmentState::On)
            .filter_map(|e| e.power_w)
            .sum();
        self.energy_wh[period as usize] += watts * dt_s / 3600.0;
        self.peak_w = self.peak_w.max(watts);
        for e in &p.equipment {
            let s = self.equipment.entry(e.id.clone()).or_default();
            s.state_s[index(e.state)] += dt_s;
            if e.state == EquipmentState::On && s.last.is_some_and(|l| l != EquipmentState::On) {
                s.starts += 1;
            }
            s.last = Some(e.state);
        }
        let inv = &p.inventory;
        // shortcut: los niveles se recalculan solo cuando cambian movimientos o lotes; una
        // reserva sola no los mueve hasta el siguiente movimiento. Pasar a un saldo por evento
        // si hace falta exactitud en lo apartado.
        let seen = (inv.movements().len(), inv.lots.len());
        if seen != self.seen || self.levels.len() != inv.materials.len() {
            self.seen = seen;
            self.levels = inv
                .materials
                .iter()
                .map(|m| (m.id.clone(), inv.available_of(&m.id), m.reorder_point))
                .collect();
        }
        for (id, level, reorder) in &self.levels {
            let s = self.materials.entry(id.clone()).or_default();
            s.level.add(*level, dt_s);
            let below = *level < *reorder;
            if below && !s.was_below {
                s.below += 1;
            }
            s.was_below = below;
        }
    }

    /// Cada lectura se mantuvo `dt_s`.
    pub fn observe_readings(&mut self, readings: &crate::readings::Readings, dt_s: f64) {
        for (id, v) in readings {
            self.sensors.entry(id.clone()).or_default().add(*v, dt_s);
        }
    }

    /// Borra lo medido; recuerda el estado de cada equipo para no contar un arranque falso.
    pub fn reset(&mut self) {
        for s in self.equipment.values_mut() {
            *s = EquipmentStats {
                last: s.last,
                ..Default::default()
            };
        }
        for s in self.materials.values_mut() {
            *s = MaterialStats {
                was_below: s.was_below,
                ..Default::default()
            };
        }
        self.sensors.clear();
        self.time_s = 0.0;
        self.energy_wh = [0.0; 3];
        self.peak_w = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equipment_time_by_state_counts_starts_and_survives_a_reset() {
        let mut p = crate::test_support::project();
        let id = p.equipment[0].id.clone();
        let mut s = PlantStats::default();
        s.observe(&p, 30.0);
        p.equipment[0].state = EquipmentState::On;
        s.observe(&p, 10.0);
        let e = &s.equipment[&id];
        assert_eq!((e.starts, e.share(EquipmentState::On)), (1, 0.25));
        s.reset();
        s.observe(&p, 5.0);
        let e = &s.equipment[&id];
        assert_eq!(
            (e.starts, e.share(EquipmentState::On)),
            (0, 1.0),
            "seguir encendido no es arrancar"
        );
    }
}
