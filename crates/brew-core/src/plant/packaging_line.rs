//! Marcha discreta de la línea de envasado en cada paso: cada máquina toma de su
//! transportador de entrada y deja en el de salida; sin material queda en hambruna y sin
//! lugar, bloqueada (ADR 0013).

use super::Plant;
use crate::equipment::EquipmentState as S;
use crate::manufacturing::Cause;
use crate::packaging::{MICRO_STOP_S, Role};

/// Normal por Box-Muller con el generador de la línea.
fn normal(rng: &mut crate::sequence::Rng, mean: f64, sd: f64) -> f64 {
    let u = rng.unit().max(1e-12);
    let v = rng.unit();
    mean + sd * (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

impl Plant {
    pub(super) fn advance_packaging(&mut self, dt_s: f64) {
        if !self.pack.running() {
            return;
        }
        let k = self.project.packaging.clone();
        let n = k.stations.len().min(self.pack.stations.len());
        let bottle_l = k.bottle_ml / 1000.0;
        // De la última a la primera: lo que sale abajo deja lugar arriba en el mismo paso.
        for i in (0..n).rev() {
            let st = &k.stations[i];
            let ratio = k.ratio(st.role) as u64;
            let state = self.project.equipment(&st.equipment_id).map(|e| e.state);
            let stopped = matches!(state, Some(S::Fault | S::Maintenance | S::OffShift) | None);
            let r = &mut self.pack.stations[i];
            if stopped {
                r.short_s = 0.0;
                continue;
            }
            if r.setup_left_s > 0.0 {
                r.setup_left_s -= dt_s;
                self.set_down(&st.equipment_id, Some(Cause::Setup));
                continue;
            }
            // Lo que hay para tomar.
            let input = if i == 0 {
                let by_plan = self.pack.planned - self.pack.started;
                let by_liquid = if st.role == Role::Filler {
                    (self.pack.liters_left / bottle_l).floor().max(0.0) as u64
                } else {
                    by_plan
                };
                by_plan.min(by_liquid)
            } else {
                self.pack.stations[i - 1].buffer as u64
            };
            let room = if i + 1 == n {
                u64::MAX
            } else {
                (st.buffer.saturating_sub(self.pack.stations[i].buffer)) as u64
            };
            let r = &mut self.pack.stations[i];
            r.progress += st.rate_per_min / 60.0 * dt_s;
            let want = r.progress.floor() as u64;
            let liquid = if st.role == Role::Filler {
                (self.pack.liters_left / bottle_l).floor().max(0.0) as u64
            } else {
                u64::MAX
            };
            let can = want.min(input / ratio).min(room).min(liquid);
            r.progress -= can as f64;
            let short = if can < want {
                r.progress = r.progress.min(1.0);
                if input / ratio < want || liquid < want {
                    Some(Cause::Starved)
                } else {
                    Some(Cause::Blocked)
                }
            } else {
                None
            };
            if short.is_some() {
                r.short_s += dt_s;
                r.free_s = 0.0;
            } else {
                r.free_s += dt_s;
                r.short_s = 0.0;
            }
            let ending = i == 0 && input == 0;
            let cause = if ending {
                None
            } else if r.short_s >= MICRO_STOP_S {
                short
            } else if r.down.is_some() && r.free_s < MICRO_STOP_S {
                r.down
            } else {
                None
            };
            // Lo que entra y lo que sale.
            let taken = can * ratio;
            if i == 0 {
                self.pack.started += taken;
            } else {
                self.pack.stations[i - 1].buffer -= taken as u32;
            }
            let mut good = 0;
            for _ in 0..can {
                let ok = match st.role {
                    Role::Filler => {
                        let rng = self
                            .pack
                            .rng
                            .get_or_insert_with(|| crate::sequence::Rng::seeded("envasado"));
                        let fill =
                            normal(rng, k.bottle_ml, k.fill_sd_ml).clamp(0.0, k.bottle_ml * 1.05);
                        let fill_l = fill / 1000.0;
                        self.pack.liters_left -= fill_l;
                        self.pack.filled_l += fill_l;
                        self.pack.undrawn_l += fill_l;
                        let full = fill >= k.min_fill_ml;
                        let pass = full && self.rejects_not(st.reject_pct);
                        if !pass {
                            self.pack.scrap_l += fill_l;
                        }
                        pass
                    }
                    _ => {
                        let pass = self.rejects_not(st.reject_pct);
                        // Una botella llena rechazada después de la llenadora es merma de cerveza.
                        let after_fill = k.stations[..i].iter().any(|s| s.role == Role::Filler);
                        if !pass && after_fill && ratio == 1 {
                            self.pack.scrap_l += bottle_l;
                        }
                        pass
                    }
                };
                if ok {
                    good += 1;
                } else {
                    self.pack.rejected += 1;
                }
            }
            let r = &mut self.pack.stations[i];
            r.taken += taken;
            r.made += can;
            r.good += good;
            if i + 1 < n {
                r.buffer += good as u32;
            }
            r.down = cause;
            // Botellas buenas al salir de la parte de botellas; cajas y tarimas aparte.
            match st.role {
                Role::CasePacker => self.pack.cases += good,
                Role::Palletizer => self.pack.pallets += good,
                _ => {}
            }
            let bottle_end = k
                .stations
                .iter()
                .rposition(|s| k.ratio(s.role) == 1)
                .unwrap_or(0);
            if i == bottle_end {
                self.pack.bottles += good;
            }
            self.set_down(&st.equipment_id, cause);
            self.count_made(&st.equipment_id, can, good, 0);
        }
        self.draw(1.0);
        if self.line_empty() {
            let change = self.finish_line();
            self.emit(change.0, crate::event::Severity::Info, change.1);
        }
    }

    fn rejects_not(&mut self, pct: f64) -> bool {
        if pct <= 0.0 {
            return true;
        }
        let rng = self
            .pack
            .rng
            .get_or_insert_with(|| crate::sequence::Rng::seeded("envasado"));
        rng.unit() * 100.0 >= pct
    }

    /// Ya no entra nada y los transportadores quedaron vacíos (lo que no alcanza para una caja
    /// o una tarima se queda suelto; lo enjuagado sin cerveza que llenar se queda como merma).
    fn line_empty(&self) -> bool {
        let k = &self.project.packaging;
        let p = &self.pack;
        let no_liquid = p.liters_left < k.bottle_ml / 1000.0;
        let filler = k
            .stations
            .iter()
            .position(|s| s.role == Role::Filler)
            .unwrap_or(0);
        let source_done = p.started >= p.planned || no_liquid;
        let last = p.stations.len().saturating_sub(1);
        let flowing = p.stations.iter().take(last).enumerate().any(|(i, r)| {
            let next = k.stations.get(i + 1).map_or(1, |s| k.ratio(s.role));
            !(no_liquid && i < filler) && r.buffer >= next
        });
        source_done && !flowing
    }
}
