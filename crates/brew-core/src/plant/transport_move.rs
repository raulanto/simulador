//! Cómo se mueven los vehículos y las bandas en un paso (ADR 0015).

use super::Plant;
use crate::event::{EventKind, Severity, TransportEvent};
use crate::transport::{JobState, SegmentUse, Transport, VehicleRun, VehicleState, shortest};

/// Avanza por la ruta a `speed` desde el instante `clock` durante a lo más `dt`. En un
/// segmento de un carril ocupado por otro (o que se liberó después de `clock`) espera en el
/// nodo: `blocked` si se acaba el paso esperando. Devuelve si llegó, los s que anduvo y los
/// que esperó.
fn travel(
    t: &Transport,
    lanes: &mut SegmentUse,
    i: usize,
    r: &mut VehicleRun,
    speed: f64,
    (clock, dt): (f64, f64),
) -> (bool, f64, f64) {
    let (mut time, mut moved, mut waited) = (0.0, 0.0, 0.0);
    r.blocked = false;
    while dt - time > 1e-12 {
        let Some(&s) = r.route.segments.get(r.leg) else {
            break;
        };
        let seg = &t.segments[s];
        let len = t.length_m(seg);
        if r.progress_m == 0.0 && seg.single_lane {
            let lane = lanes.entry(s).or_default();
            match lane.holder {
                Some(other) if other != i => {
                    r.blocked = true;
                    waited += dt - time;
                    break;
                }
                _ => {
                    // Libre desde `free_at`: si fue después de ahora, espera hasta entonces.
                    let wait = (lane.free_at - (clock + time)).max(0.0);
                    if wait >= dt - time {
                        r.blocked = true;
                        waited += dt - time;
                        break;
                    }
                    time += wait;
                    waited += wait;
                    lane.holder = Some(i);
                }
            }
        }
        let step = ((dt - time) * speed).min(len - r.progress_m).max(0.0);
        r.progress_m += step;
        r.distance_m += step;
        time += step / speed;
        moved += step / speed;
        if r.progress_m >= len - 1e-9 {
            if seg.single_lane
                && let Some(lane) = lanes.get_mut(&s)
            {
                lane.holder = None;
                lane.free_at = clock + time;
            }
            r.leg += 1;
            r.progress_m = 0.0;
            if let Some(n) = r.route.nodes.get(r.leg) {
                r.at = n.clone();
            }
        }
    }
    (r.leg >= r.route.segments.len(), moved, waited)
}

impl Plant {
    /// Mueve cada vehículo; el tiempo que sobra al terminar una fase sigue en la próxima del
    /// mismo paso. Devuelve los viajes entregados y quién los llevó.
    pub(super) fn move_vehicles(&mut self, dt: f64) -> Vec<(u64, String)> {
        let now = self.sim_time_s;
        let t = &self.project.transport;
        let run = &mut self.transport;
        let mut done = Vec::new();
        let mut charging = Vec::new();
        for (i, v) in t.vehicles.iter().enumerate() {
            let Some(r) = run.vehicles.get_mut(i) else {
                continue;
            };
            if r.down {
                r.down_s += dt;
                continue;
            }
            let job = r
                .job
                .and_then(|id| run.jobs.iter().position(|j| j.id == id));
            let mut left = dt;
            // Cada vuelta gasta tiempo o cambia de fase; el tope evita un ciclo sin fin.
            for _ in 0..8 {
                if left <= 1e-12 {
                    break;
                }
                match r.state {
                    VehicleState::Idle => break,
                    VehicleState::ToPickup | VehicleState::Delivering | VehicleState::ToCharger => {
                        let speed = if r.state == VehicleState::Delivering {
                            v.speed_loaded
                        } else {
                            v.speed_empty
                        };
                        let clock = now - left;
                        let (arrived, moved, waited) =
                            travel(t, &mut run.lanes, i, r, speed, (clock, left));
                        if let Some(b) = &v.battery {
                            r.battery_pct =
                                (r.battery_pct - moved / (b.autonomy_min * 60.0) * 100.0).max(0.0);
                        }
                        let spent = if r.blocked || !arrived {
                            left
                        } else {
                            moved + waited
                        };
                        match r.state {
                            VehicleState::ToPickup => r.empty_s += moved,
                            VehicleState::Delivering => r.loaded_s += moved,
                            _ => {}
                        }
                        r.congestion_s += waited;
                        if r.state != VehicleState::ToCharger {
                            r.busy_s += spent;
                        }
                        let at = clock + moved + waited;
                        left -= spent;
                        if !arrived || r.blocked {
                            continue;
                        }
                        r.state = match r.state {
                            VehicleState::ToPickup => {
                                let along = r
                                    .extra
                                    .iter()
                                    .filter_map(|id| run.jobs.iter().position(|j| j.id == *id));
                                for j in job.into_iter().chain(along.collect::<Vec<_>>()) {
                                    run.jobs[j].picked_s = Some(at);
                                    run.wait_sum_s += at - run.jobs[j].created_s;
                                }
                                r.timer_s = v.load_s;
                                VehicleState::Loading
                            }
                            VehicleState::Delivering => {
                                r.timer_s = v.unload_s;
                                VehicleState::Unloading
                            }
                            _ => VehicleState::Charging,
                        };
                    }
                    VehicleState::Loading | VehicleState::Unloading => {
                        let used = r.timer_s.min(left).max(0.0);
                        r.timer_s -= used;
                        r.busy_s += used;
                        left -= used;
                        if r.timer_s > 1e-12 {
                            continue;
                        }
                        if r.state == VehicleState::Loading {
                            let to = job.map(|j| run.jobs[j].to.clone());
                            r.route = to
                                .and_then(|to| shortest(t, &r.at, &to))
                                .unwrap_or_default();
                            (r.leg, r.progress_m) = (0, 0.0);
                            r.state = VehicleState::Delivering;
                            continue;
                        }
                        if let Some(id) = r.job.take() {
                            done.push((id, v.name.clone()));
                            run.loads += 1;
                        }
                        for id in r.extra.drain(..) {
                            done.push((id, v.name.clone()));
                            run.loads += 1;
                        }
                        r.trips += 1;
                        r.state = VehicleState::Idle;
                        if let Some(b) = &v.battery
                            && r.battery_pct <= b.low_pct
                            && let Some(route) = shortest(t, &r.at, &b.charger)
                        {
                            r.route = route;
                            (r.leg, r.progress_m) = (0, 0.0);
                            r.state = VehicleState::ToCharger;
                            charging.push(v.name.clone());
                        }
                    }
                    VehicleState::Charging => {
                        let rate = v
                            .battery
                            .as_ref()
                            .map_or(100.0, |b| 100.0 / (b.charge_min * 60.0));
                        let used = ((100.0 - r.battery_pct) / rate).min(left).max(0.0);
                        r.charge_s += used;
                        r.battery_pct = (r.battery_pct + rate * used).min(100.0);
                        left -= used;
                        if r.battery_pct >= 100.0 - 1e-9 {
                            r.battery_pct = 100.0;
                            r.state = VehicleState::Idle;
                        }
                    }
                }
            }
        }
        for vehicle in charging {
            let kind = EventKind::Transport(TransportEvent::Charging { vehicle });
            self.emit(
                crate::id::ElementId::new("transporte"),
                Severity::Info,
                kind,
            );
        }
        done
    }

    /// Mueve las cargas sobre cada banda y sube las que esperan si hay lugar en la entrada.
    pub(super) fn move_conveyors(&mut self, dt: f64) -> Vec<(u64, String)> {
        use crate::equipment::EquipmentState::{Fault, Maintenance, OffShift};
        let now = self.sim_time_s;
        let mut done = Vec::new();
        for c in &self.project.transport.conveyors {
            let stopped = c.equipment_id.as_ref().is_some_and(|e| {
                self.project
                    .equipment(e)
                    .is_some_and(|e| matches!(e.state, Fault | Maintenance | OffShift))
            });
            let run = self.transport.conveyors.entry(c.id.clone()).or_default();
            if !stopped {
                for item in &mut run.items {
                    item.1 += c.speed * dt;
                }
            }
            let (arrived, stay): (Vec<_>, Vec<_>) =
                run.items.iter().partition(|(_, at)| *at >= c.length_m);
            run.items = stay;
            run.carried += arrived.len() as u32;
            done.extend(arrived.into_iter().map(|(id, _)| (id, c.name.clone())));
            let cells = (c.length_m / c.cell_m).floor().max(1.0) as usize;
            let mut entry_free = run.items.iter().all(|(_, at)| *at >= c.cell_m);
            for j in &mut self.transport.jobs {
                if !(entry_free && run.items.len() < cells) {
                    break;
                }
                if j.state == JobState::Waiting && j.conveyor.as_ref() == Some(&c.id) {
                    j.state = JobState::OnConveyor;
                    j.picked_s = Some(now);
                    self.transport.wait_sum_s += now - j.created_s;
                    run.items.push((j.id, 0.0));
                    entry_free = false;
                }
            }
            if !run.items.is_empty() {
                run.busy_s += dt;
            }
            run.load_s += run.items.len() as f64 * dt;
        }
        done
    }
}
