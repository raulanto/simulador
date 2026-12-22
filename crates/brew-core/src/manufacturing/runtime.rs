//! Lo que pasa en la corrida: edad de cada equipo hasta su próxima falla, reparaciones y
//! órdenes de mantenimiento, técnicos ocupados, paros con causa y los tiempos y piezas que da
//! el OEE. No se guarda en el proyecto.

use std::collections::{BTreeMap, VecDeque};

use super::{Cause, Downtime};
use crate::equipment::EquipmentState;
use crate::id::ElementId;
use crate::sequence::Rng;

/// Segundos de cada equipo por categoría del OEE, desde el último reinicio.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Times {
    pub off_shift: f64,
    pub failure: f64,
    pub maintenance: f64,
    pub setup: f64,
    pub starved: f64,
    pub blocked: f64,
    pub no_operator: f64,
    /// Encendido y sin paro.
    pub running: f64,
    /// Apagado sin causa: sin demanda.
    pub idle: f64,
}

impl Times {
    pub fn total(&self) -> f64 {
        self.off_shift
            + self.failure
            + self.maintenance
            + self.setup
            + self.starved
            + self.blocked
            + self.no_operator
            + self.running
            + self.idle
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Repair {
    /// `None` mientras espera técnico.
    pub until_s: Option<f64>,
    /// Estado al que vuelve.
    pub restore: EquipmentState,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Machine {
    /// Edad desde la última reparación o renovación, en la unidad de su base.
    pub age: f64,
    pub next_fail: Option<f64>,
    /// Desde el arranque, sin reinicios: los usan los planes de mantenimiento.
    pub calendar_h: f64,
    pub run_h: f64,
    pub cycles: u32,
    pub repair: Option<Repair>,
    /// Estado a recuperar al volver el turno.
    pub shift_restore: Option<EquipmentState>,
    /// Paro abierto que no es falla ni mantenimiento (cambio, hambruna, bloqueo, sin operador).
    pub down: Option<Cause>,
    pub times: Times,
    /// Piezas o unidades hechas, buenas y rechazadas al arrancar, desde el último reinicio.
    pub total: u64,
    pub good: u64,
    pub startup_rejects: u64,
    /// Fallas y horas de reparación desde el último reinicio.
    pub failures: u32,
    pub repair_h: f64,
    pub maintenance_h: f64,
    pub(crate) rng: Option<Rng>,
    pub(crate) last: Option<EquipmentState>,
    /// Arrancó en este paso (para la edad por ciclos).
    pub(crate) started: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OrderState {
    Waiting,
    Working { until_s: f64 },
    Done { at_s: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub plan_id: ElementId,
    pub equipment_id: ElementId,
    pub due_s: f64,
    pub state: OrderState,
    pub restore: EquipmentState,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Job {
    Repair(ElementId),
    Order(usize),
}

/// Lo que llevaban los contadores al hacerse el último mantenimiento de un plan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mark {
    pub calendar_h: f64,
    pub run_h: f64,
    pub cycles: u32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Runtime {
    pub machines: BTreeMap<ElementId, Machine>,
    pub orders: Vec<Order>,
    pub downtime: Vec<Downtime>,
    pub marks: BTreeMap<ElementId, Mark>,
    pub(crate) queue: VecDeque<Job>,
    pub busy: u32,
    /// Desde cuándo cuentan los tiempos (inicio o último reinicio de estadísticas).
    pub since_s: f64,
}

/// shortcut: se guardan los últimos 5 000 paros y 2 000 órdenes; subir si un experimento largo
/// necesita el Pareto completo de todas sus horas.
const KEEP_DOWNTIME: usize = 5_000;
const KEEP_ORDERS: usize = 2_000;

impl Runtime {
    pub fn machine(&self, id: &ElementId) -> Option<&Machine> {
        self.machines.get(id)
    }

    /// Abre un paro de `cause`.
    pub(crate) fn open(&mut self, id: &ElementId, cause: Cause, now_s: f64) {
        if self
            .downtime
            .iter()
            .any(|d| &d.equipment_id == id && d.cause == cause && d.to_s.is_none())
        {
            return;
        }
        self.downtime.push(Downtime {
            equipment_id: id.clone(),
            cause,
            from_s: now_s,
            to_s: None,
        });
        if self.downtime.len() > KEEP_DOWNTIME {
            self.downtime.remove(0);
        }
    }

    /// Cierra el paro abierto de `cause`; devuelve sus horas.
    pub(crate) fn close(&mut self, id: &ElementId, cause: Cause, now_s: f64) -> f64 {
        self.downtime
            .iter_mut()
            .filter(|d| &d.equipment_id == id && d.cause == cause && d.to_s.is_none())
            .map(|d| {
                d.to_s = Some(now_s);
                (now_s - d.from_s) / 3600.0
            })
            .sum()
    }

    pub(crate) fn trim_orders(&mut self) {
        if self.orders.len() > KEEP_ORDERS
            && let Some(i) = self
                .orders
                .iter()
                .position(|o| matches!(o.state, OrderState::Done { .. }))
        {
            self.orders.remove(i);
            for j in &mut self.queue {
                if let Job::Order(k) = j
                    && *k > i
                {
                    *k -= 1;
                }
            }
        }
    }

    /// Borra lo medido (fin del calentamiento); la edad y las órdenes siguen.
    pub fn reset(&mut self, now_s: f64) {
        self.since_s = now_s;
        for m in self.machines.values_mut() {
            m.times = Times::default();
            m.total = 0;
            m.good = 0;
            m.startup_rejects = 0;
            m.failures = 0;
            m.repair_h = 0.0;
            m.maintenance_h = 0.0;
        }
    }

    /// Fallas, horas de reparación y de mantenimiento de todos los equipos desde el reinicio.
    pub fn totals(&self) -> (u32, f64, f64) {
        self.machines.values().fold((0, 0.0, 0.0), |(n, r, m), x| {
            (n + x.failures, r + x.repair_h, m + x.maintenance_h)
        })
    }
}
