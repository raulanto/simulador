//! Marcha de la manufactura en cada paso (ADR 0012): turnos, edad y fallas, reparaciones y
//! mantenimiento con los técnicos que haya, y los tiempos del OEE.

use super::{Change, Plant};
use crate::command::CommandError;
use crate::equipment::EquipmentState as S;
use crate::event::{EventKind, ManufacturingEvent as Ev, Severity};
use crate::id::ElementId;
use crate::manufacturing::{Basis, Cause, Job, Order, OrderState, Repair, Runtime, Trigger};
use crate::sequence::Rng;

impl Plant {
    /// Fallas, órdenes, paros y tiempos del OEE de la corrida.
    pub fn manufacturing(&self) -> &Runtime {
        &self.mfg
    }

    pub(super) fn advance_manufacturing(&mut self, dt_s: f64) {
        let now = self.sim_time_s;
        self.account_times(dt_s);
        if self.run.as_ref().is_none_or(|r| r.status.is_over()) {
            let idle: Vec<ElementId> = self
                .mfg
                .machines
                .iter()
                .filter(|(_, m)| m.down == Some(Cause::NoOperator))
                .map(|(id, _)| id.clone())
                .collect();
            for id in idle {
                self.set_down(&id, None);
            }
        }
        self.shifts();
        self.age_and_fail(now, dt_s / 3600.0);
        self.finish_jobs(now);
        self.due_orders(now);
        self.start_jobs(now);
    }

    fn mfg_event(&mut self, id: &ElementId, ev: Ev) {
        let sev = if ev.is_warning() {
            Severity::Warning
        } else {
            Severity::Info
        };
        self.emit(id.clone(), sev, EventKind::Manufacturing(ev));
    }

    fn change_state(&mut self, id: &ElementId, to: S) {
        let Some(from) = self.project.equipment(id).map(|e| e.state) else {
            return;
        };
        if from != to {
            self.set_state(id, to);
            self.emit(
                id.clone(),
                Severity::Info,
                EventKind::EquipmentStateChanged { from, to },
            );
        }
    }

    /// Vuelve a `to`; si era encendido y ya no se puede (paro, interbloqueo, sin tensión), apagado.
    fn restore(&mut self, id: &ElementId, to: S) {
        let to = if to == S::On
            && (self.emergency
                || self.interlock_status(id).is_err()
                || self.unpowered(id).is_some())
        {
            S::Off
        } else {
            to
        };
        self.change_state(id, to);
    }

    fn account_times(&mut self, dt_s: f64) {
        for e in &self.project.equipment {
            let m = self.mfg.machines.entry(e.id.clone()).or_default();
            let t = &mut m.times;
            let slot = match (e.state, m.down) {
                (S::OffShift, _) => &mut t.off_shift,
                (S::Fault, _) => &mut t.failure,
                (S::Maintenance, _) => &mut t.maintenance,
                (_, Some(Cause::Setup)) => &mut t.setup,
                (_, Some(Cause::Starved)) => &mut t.starved,
                (_, Some(Cause::Blocked)) => &mut t.blocked,
                (_, Some(Cause::NoOperator)) => &mut t.no_operator,
                (S::On, _) => &mut t.running,
                _ => &mut t.idle,
            };
            *slot += dt_s;
            m.calendar_h += dt_s / 3600.0;
            if e.state == S::On {
                m.run_h += dt_s / 3600.0;
                if m.last.is_some_and(|l| l != S::On) {
                    m.cycles += 1;
                    m.started = true;
                }
            }
            m.last = Some(e.state);
        }
    }

    fn shifts(&mut self) {
        let mfg = &self.project.manufacturing;
        let now = self.sim_time_s;
        let moves: Vec<(ElementId, bool, S)> = self
            .project
            .equipment
            .iter()
            .filter_map(|e| {
                let on = mfg
                    .calendar_of(&e.id)
                    .is_none_or(|c| c.capacity_at(&mfg.clock, now) > 0);
                match (on, e.state) {
                    (false, S::On | S::Off) => Some((e.id.clone(), false, e.state)),
                    (true, S::OffShift) => Some((e.id.clone(), true, e.state)),
                    _ => None,
                }
            })
            .collect();
        for (id, on, state) in moves {
            let m = self.mfg.machines.entry(id.clone()).or_default();
            if on {
                let back = m.shift_restore.take().unwrap_or(S::Off);
                self.restore(&id, back);
            } else {
                m.shift_restore = Some(state);
                self.change_state(&id, S::OffShift);
            }
        }
    }

    fn age_and_fail(&mut self, now: f64, dt_h: f64) {
        let seed = self.project.settings.simulation.seed;
        let failures = self.project.manufacturing.failures.clone();
        for f in failures.iter().filter(|f| f.enabled) {
            let id = &f.equipment_id;
            let Some(state) = self.project.equipment(id).map(|e| e.state) else {
                continue;
            };
            let m = self.mfg.machines.entry(id.clone()).or_default();
            let started = std::mem::take(&mut m.started);
            // Alguien la restableció a mano: se acaba la reparación.
            if state != S::Fault && m.repair.is_some() {
                m.repair = None;
                m.age = 0.0;
                m.next_fail = None;
                self.mfg.queue.retain(|j| j != &Job::Repair(id.clone()));
                let hours = self.mfg.close(id, Cause::Failure, now);
                if let Some(m) = self.mfg.machines.get_mut(id) {
                    m.repair_h += hours;
                }
                continue;
            }
            let rng = m
                .rng
                .get_or_insert_with(|| Rng::seeded(&format!("{seed}/{id}/fallas")));
            let next = *m.next_fail.get_or_insert_with(|| f.ttf.sample(rng));
            match f.basis {
                Basis::Calendar if state != S::Fault => m.age += dt_h,
                Basis::Operating if state == S::On => m.age += dt_h,
                Basis::Cycles if started => m.age += 1.0,
                _ => {}
            }
            let m = &self.mfg.machines[id];
            let fails = m.repair.is_none()
                && (state == S::Fault || (state != S::Maintenance && m.age >= next));
            if !fails {
                continue;
            }
            let age = m.age;
            let restore = match state {
                S::On | S::OffShift => state,
                _ => S::Off,
            };
            if let Some(m) = self.mfg.machines.get_mut(id) {
                m.repair = Some(Repair {
                    until_s: None,
                    restore,
                });
                m.failures += 1;
            }
            self.mfg.open(id, Cause::Failure, now);
            self.mfg.queue.push_back(Job::Repair(id.clone()));
            if state != S::Fault {
                self.change_state(id, S::Fault);
                self.mfg_event(
                    id,
                    Ev::Failed {
                        age,
                        unit: f.basis.unit().into(),
                    },
                );
            }
        }
    }

    fn finish_jobs(&mut self, now: f64) {
        let done: Vec<ElementId> = self
            .mfg
            .machines
            .iter()
            .filter(|(_, m)| {
                m.repair
                    .as_ref()
                    .is_some_and(|r| r.until_s.is_some_and(|u| u <= now))
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in done {
            let Some(r) = self.mfg.machines.get_mut(&id).and_then(|m| m.repair.take()) else {
                continue;
            };
            self.mfg.busy = self.mfg.busy.saturating_sub(1);
            let hours = self.mfg.close(&id, Cause::Failure, now);
            if let Some(m) = self.mfg.machines.get_mut(&id) {
                m.repair_h += hours;
                m.age = 0.0;
                m.next_fail = None;
            }
            if self
                .project
                .equipment(&id)
                .is_some_and(|e| e.state == S::Fault)
            {
                self.restore(&id, r.restore);
            }
            self.mfg_event(&id, Ev::Repaired { hours });
        }
        for i in 0..self.mfg.orders.len() {
            let o = &self.mfg.orders[i];
            let OrderState::Working { until_s } = o.state else {
                continue;
            };
            if until_s > now {
                continue;
            }
            let (id, plan_id, restore) = (o.equipment_id.clone(), o.plan_id.clone(), o.restore);
            self.mfg.orders[i].state = OrderState::Done { at_s: now };
            self.mfg.busy = self.mfg.busy.saturating_sub(1);
            let Some(plan) = self.project.manufacturing.plan(&plan_id).cloned() else {
                continue;
            };
            let hours = plan.duration_h;
            self.mfg.close(&id, Cause::Maintenance, now);
            if let Some(m) = self.mfg.machines.get_mut(&id) {
                m.maintenance_h += hours;
                if plan.renews {
                    m.age = 0.0;
                    m.next_fail = None;
                }
                let mark = crate::manufacturing::Mark {
                    calendar_h: m.calendar_h,
                    run_h: m.run_h,
                    cycles: m.cycles,
                };
                self.mfg.marks.insert(plan_id, mark);
            }
            if self
                .project
                .equipment(&id)
                .is_some_and(|e| e.state == S::Maintenance)
            {
                self.restore(&id, restore);
            }
            self.mfg_event(
                &id,
                Ev::MaintenanceDone {
                    plan: plan.name,
                    hours,
                },
            );
        }
    }

    fn due_orders(&mut self, now: f64) {
        let plans = self.project.manufacturing.plans.clone();
        for p in plans.iter().filter(|p| p.enabled) {
            let open = self
                .mfg
                .orders
                .iter()
                .any(|o| o.plan_id == p.id && !matches!(o.state, OrderState::Done { .. }));
            let Some(m) = self.mfg.machines.get(&p.equipment_id) else {
                continue;
            };
            if open {
                continue;
            }
            let mark = self.mfg.marks.get(&p.id).copied().unwrap_or_default();
            let due = match p.trigger {
                Trigger::Calendar { every_h } => m.calendar_h - mark.calendar_h >= every_h,
                Trigger::RunHours { every_h } => m.run_h - mark.run_h >= every_h,
                Trigger::Cycles { every } => m.cycles - mark.cycles.min(m.cycles) >= every,
            };
            if due {
                self.queue_order(p.id.clone(), p.equipment_id.clone(), now);
                self.mfg_event(
                    &p.equipment_id,
                    Ev::MaintenanceDue {
                        plan: p.name.clone(),
                    },
                );
            }
        }
    }

    fn queue_order(&mut self, plan_id: ElementId, equipment_id: ElementId, now: f64) {
        self.mfg.trim_orders();
        self.mfg.orders.push(Order {
            plan_id,
            equipment_id,
            due_s: now,
            state: OrderState::Waiting,
            restore: S::Off,
        });
        let i = self.mfg.orders.len() - 1;
        self.mfg.queue.push_back(Job::Order(i));
    }

    fn start_jobs(&mut self, now: f64) {
        let techs = self.project.manufacturing.technicians;
        loop {
            if techs > 0 && self.mfg.busy >= techs {
                return;
            }
            // Las reparaciones van antes que el preventivo; una orden espera si su equipo falló.
            let pick = self
                .mfg
                .queue
                .iter()
                .position(|j| matches!(j, Job::Repair(_)))
                .or_else(|| {
                    self.mfg.queue.iter().position(|j| match j {
                        Job::Order(i) => self.mfg.orders.get(*i).is_some_and(|o| {
                            self.project
                                .equipment(&o.equipment_id)
                                .is_some_and(|e| e.state != S::Fault)
                        }),
                        Job::Repair(_) => false,
                    })
                });
            let Some(job) = pick.and_then(|k| self.mfg.queue.remove(k)) else {
                return;
            };
            self.mfg.busy += 1;
            match job {
                Job::Repair(id) => self.start_repair(&id, now),
                Job::Order(i) => self.start_order(i, now),
            }
        }
    }

    fn start_repair(&mut self, id: &ElementId, now: f64) {
        let ttr = self.project.manufacturing.failure(id).map(|f| f.ttr);
        let seed = self.project.settings.simulation.seed;
        let Some(m) = self.mfg.machines.get_mut(id) else {
            return;
        };
        let rng = m
            .rng
            .get_or_insert_with(|| Rng::seeded(&format!("{seed}/{id}/fallas")));
        let h = ttr.map_or(0.0, |t| t.sample(rng));
        if let Some(r) = &mut m.repair {
            r.until_s = Some(now + h * 3600.0);
        }
        self.mfg_event(id, Ev::RepairStarted);
    }

    fn start_order(&mut self, i: usize, now: f64) {
        let Some(o) = self.mfg.orders.get(i) else {
            return;
        };
        let id = o.equipment_id.clone();
        let Some(plan) = self.project.manufacturing.plan(&o.plan_id).cloned() else {
            self.mfg.orders[i].state = OrderState::Done { at_s: now };
            self.mfg.busy = self.mfg.busy.saturating_sub(1);
            return;
        };
        let state = self.project.equipment(&id).map_or(S::Off, |e| e.state);
        let o = &mut self.mfg.orders[i];
        o.state = OrderState::Working {
            until_s: now + plan.duration_h * 3600.0,
        };
        if plan.stops {
            o.restore = if matches!(state, S::On | S::OffShift) {
                state
            } else {
                S::Off
            };
            self.mfg.open(&id, Cause::Maintenance, now);
            self.change_state(&id, S::Maintenance);
        }
        self.mfg_event(&id, Ev::MaintenanceStarted { plan: plan.name });
    }

    /// Abre o cierra un paro con causa sin cambiar el estado (cambio de formato, hambruna,
    /// bloqueo o sin operador); lo usan las líneas de envasado.
    pub(crate) fn set_down(&mut self, id: &ElementId, cause: Option<Cause>) {
        let now = self.sim_time_s;
        let m = self.mfg.machines.entry(id.clone()).or_default();
        let before = m.down;
        if before == cause {
            return;
        }
        m.down = cause;
        if let Some(c) = before {
            self.mfg.close(id, c, now);
            self.mfg_event(
                id,
                Ev::Resumed {
                    cause: c.label().to_lowercase(),
                },
            );
        }
        if let Some(c) = cause {
            self.mfg.open(id, c, now);
            self.mfg_event(
                id,
                Ev::Stopped {
                    cause: c.label().to_lowercase(),
                },
            );
        }
    }

    /// Cuenta piezas hechas (y buenas) para el OEE.
    pub(crate) fn count_made(&mut self, id: &ElementId, total: u64, good: u64, startup: u64) {
        let m = self.mfg.machines.entry(id.clone()).or_default();
        m.total += total;
        m.good += good;
        m.startup_rejects += startup;
    }

    /// Hace ya un mantenimiento del plan (orden manual).
    pub(super) fn run_plan_now(&mut self, plan_id: &ElementId) -> Result<Change, CommandError> {
        let plan = self
            .project
            .manufacturing
            .plan(plan_id)
            .cloned()
            .ok_or_else(|| {
                CommandError::InvalidParameter(format!("no existe el plan {plan_id}"))
            })?;
        if self
            .mfg
            .orders
            .iter()
            .any(|o| &o.plan_id == plan_id && !matches!(o.state, OrderState::Done { .. }))
        {
            return Err(CommandError::InvalidParameter(format!(
                "«{}» ya tiene una orden abierta",
                plan.name
            )));
        }
        self.queue_order(plan.id.clone(), plan.equipment_id.clone(), self.sim_time_s);
        let now = self.sim_time_s;
        self.start_jobs(now);
        Ok((
            plan.equipment_id,
            EventKind::Manufacturing(Ev::MaintenanceDue { plan: plan.name }),
        ))
    }
}
