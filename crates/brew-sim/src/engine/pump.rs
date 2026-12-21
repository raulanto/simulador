//! Bombas y tomas. El caudal de una bomba sale del punto de operación: su curva H–Q (de la
//! ficha) contra la del sistema de su ruta (fricción, accesorios, desnivel y los problemas
//! introducidos en las líneas). Después el líquido recorre la ruta línea por línea: se retrasa,
//! se pierde por fugas o rupturas y se enfría al pasar por el intercambiador.

use brew_core::piping::{LineData, Observation, PipeFault, PipeObservation, hydraulics as h};
use brew_core::{ElementId, Project};

use super::Simulation;
use super::pipe::{PUMP_HEAD_PA, PipeState, water};
use crate::flow::{self, PUMP_LPS, SUPPLY_LPS};
use crate::vessel::{Liquid, WATER_DENSITY};

/// NPSH requerido por defecto, m, si la ficha de la bomba no lo trae.
const NPSH_REQUIRED_M: f64 = 2.0;
/// Salida del intercambiador de placas con agua de red, en °C.
const HX_OUT_C: f64 = 20.0;
/// Rugosidad que agrega una capa de ensuciamiento, m.
const FOULED_ROUGHNESS_M: f64 = 0.5e-3;
/// K de una bolsa de aire.
const AIR_LOCK_K: f64 = 40.0;

/// Una línea de la ruta con lo que vale para el cálculo en este paso.
struct Segment {
    id: ElementId,
    cooled: bool,
    data: Option<LineData>,
    /// `None`: cerrada (obstruida del todo o congelada).
    line: Option<h::Line>,
    fault: Option<PipeFault>,
}

/// Si lo que retiene la línea está a su punto de congelación o por debajo (sin falla
/// programada: sale de la temperatura de la línea).
pub(super) fn freezes(c: &brew_core::Connection, temp_c: f64) -> Option<f64> {
    let at = c.spec.as_ref()?.service.freezes_at_c()?;
    (temp_c <= at).then_some(at)
}

fn segment(project: &Project, id: ElementId, cooled: bool, now_s: f64, temp_c: f64) -> Segment {
    let c = project.connections.iter().find(|c| c.id == id);
    let data = c.and_then(|c| project.line_data(c));
    let fault = c
        .and_then(|c| c.fault)
        .filter(|f| f.active(now_s))
        .map(|f| f.fault)
        .or_else(|| {
            c.and_then(|c| freezes(c, temp_c))
                .map(|_| PipeFault::Freeze)
        });
    let line = data.and_then(|d| effective(d.line, fault));
    Segment {
        id,
        cooled,
        data,
        line,
        fault,
    }
}

/// La línea con el efecto físico del problema; `None` si queda cerrada.
fn effective(mut line: h::Line, fault: Option<PipeFault>) -> Option<h::Line> {
    match fault {
        Some(PipeFault::Blockage { pct }) if pct >= 100.0 => return None,
        Some(PipeFault::Blockage { pct }) => {
            // Contracción y expansión por el área libre r (Cc = 0,62).
            let r = 1.0 - pct / 100.0;
            line.k_sum += (1.0 / (0.62 * r) - 1.0).powi(2);
        }
        Some(PipeFault::Fouling { mm }) => {
            line.d_m -= 2.0 * mm / 1000.0;
            line.roughness_m += FOULED_ROUGHNESS_M;
            if line.d_m <= 0.0 {
                return None;
            }
        }
        Some(PipeFault::AirLock) => line.k_sum += AIR_LOCK_K,
        Some(PipeFault::Freeze) => return None,
        Some(PipeFault::StuckValve { open_pct }) if open_pct <= 0.0 => return None,
        Some(PipeFault::StuckValve { open_pct }) => {
            // Válvula trabada en una apertura: como una restricción del área libre.
            let r = (open_pct / 100.0).min(1.0);
            line.k_sum += (1.0 / (0.62 * r) - 1.0).powi(2);
        }
        _ => {}
    }
    Some(line)
}

fn fluid(d: Option<&LineData>, l: &Liquid) -> h::Fluid {
    h::Fluid {
        density: l.density,
        viscosity: d.map_or(1.0e-3, |d| d.fluid.viscosity),
    }
}

/// Altura que pide la ruta, m.
fn system_head(q: f64, segs: &[Segment], l: &Liquid) -> f64 {
    segs.iter()
        .filter_map(|s| Some(h::system_head_m(q, s.line?, fluid(s.data.as_ref(), l))))
        .sum()
}

impl Simulation {
    fn segments(&self, project: &Project, start: &ElementId) -> Vec<Segment> {
        let now = self.time_s();
        flow::route(project, start)
            .into_iter()
            .map(|(id, cooled)| {
                let temp_c = self.pipe_temp_c(&id);
                segment(project, id, cooled, now, temp_c)
            })
            .collect()
    }

    pub(super) fn pump(&mut self, project: &Project, pump: &ElementId, dt: f64) {
        let (Some(from), Some(path)) = (
            flow::upstream(project, pump),
            flow::downstream(project, pump),
        ) else {
            return;
        };
        let Some(src) = self.vessels.get(&from) else {
            return;
        };
        let liquid = src.liquid();
        let surface_pa = src.pressure_pa;
        let segs = self.segments(project, pump);
        let rated = project
            .equipment(pump)
            .and_then(|e| project.component_of(e))
            .and_then(|t| Some((t.design.rated_flow_lps?, t.design.rated_head_m?)));
        let hydraulic = rated.filter(|_| segs.iter().all(|s| s.data.is_some()));
        let closed = segs.iter().any(|s| s.data.is_some() && s.line.is_none());
        let mut q = match hydraulic {
            _ if closed => 0.0,
            Some((qn, hn)) => h::operating_point(
                h::runout_lps(qn),
                |q| h::pump_head_m(q, qn, hn),
                |q| system_head(q, &segs, &liquid),
            ),
            None => PUMP_LPS,
        };
        // Succión: NPSH disponible contra el requerido.
        let suction: Vec<&Segment> = segs
            .iter()
            .take(flow::suction(project, pump).len())
            .collect();
        let static_m = suction
            .iter()
            .filter_map(|s| {
                project
                    .connections
                    .iter()
                    .find(|c| c.id == s.id)?
                    .spec
                    .as_ref()
            })
            .map(|s| (s.elevation_from_mm - s.elevation_to_mm) / 1000.0)
            .sum::<f64>();
        let loss_m: f64 = suction
            .iter()
            .filter_map(|s| Some(h::head_loss_m(q, s.line?, fluid(s.data.as_ref(), &liquid))))
            .sum();
        let npsh_a = h::npsh_available_m(
            surface_pa,
            static_m,
            loss_m,
            liquid.temp_c,
            fluid(None, &liquid),
        );
        self.npsh.insert(pump.clone(), npsh_a);
        let npsh_r = project
            .equipment(pump)
            .and_then(|e| project.component_of(e))
            .and_then(|t| t.design.npsh_required_m)
            .unwrap_or(NPSH_REQUIRED_M);
        if q > 0.0 && npsh_a < npsh_r {
            q *= (npsh_a / npsh_r).clamp(0.3, 1.0);
            self.observe(
                pump,
                Observation::Cavitation {
                    npsh_a_m: npsh_a,
                    npsh_r_m: npsh_r,
                },
            );
        }
        if segs.iter().any(|s| s.fault == Some(PipeFault::AirLock)) {
            // El aire va y viene: el caudal oscila.
            q *= if self.steps.is_multiple_of(2) {
                1.0
            } else {
                0.6
            };
        }
        let moved = self.vessels.get_mut(&from).map_or(0.0, |v| v.drain(q * dt));
        let head_m = hydraulic.map(|(qn, hn)| h::pump_head_m(moved / dt, qn, hn));
        let (arrived, out) = self.walk(&segs, moved, liquid, dt, head_m);
        for s in &segs {
            self.driven.insert(s.id.clone(), pump.clone());
        }
        if let Some(hx) = &path.through_hx
            && moved > 0.0
        {
            self.hx_out.insert(hx.clone(), liquid.temp_c.min(HX_OUT_C));
        }
        if let Some(dst) = self.vessels.get_mut(&path.to) {
            dst.pour(arrived, out);
        }
        self.flows.insert(pump.clone(), moved / dt);
    }

    pub(super) fn supply(&mut self, project: &Project, valve: &ElementId, dt: f64) {
        let Some(path) = flow::downstream(project, valve) else {
            return;
        };
        if path.port.starts_with("co2") {
            if let Some(dst) = self.vessels.get_mut(&path.to) {
                dst.pressure_pa =
                    (dst.pressure_pa + super::CO2_PA_PER_S * dt).min(super::CO2_REGULATOR_PA);
            }
            return;
        }
        let segs = self.segments(project, valve);
        if segs.iter().any(|s| s.data.is_some() && s.line.is_none()) {
            return;
        }
        let (arrived, _) = self.walk(&segs, SUPPLY_LPS * dt, water(self.ambient_c), dt, None);
        if let Some(dst) = self.vessels.get_mut(&path.to) {
            dst.fill(arrived, self.ambient_c, WATER_DENSITY);
        }
    }

    /// Lleva `litres` por la ruta: cada línea retrasa, enfría tras el intercambiador y pierde
    /// lo que se fuga. Devuelve lo que llega y cómo llega.
    fn walk(
        &mut self,
        segs: &[Segment],
        litres: f64,
        mut liquid: Liquid,
        dt: f64,
        head_m: Option<f64>,
    ) -> (f64, Liquid) {
        let mut left = litres;
        let mut head = head_m;
        for s in segs {
            if s.cooled {
                liquid.temp_c = liquid.temp_c.min(HX_OUT_C);
            }
            let lps = left / dt;
            let f = fluid(s.data.as_ref(), &liquid);
            let mut state = PipeState {
                lps,
                pressure_pa: head.map_or(PUMP_HEAD_PA, |m| h::pressure_pa(m.max(0.0), f)),
                ..Default::default()
            };
            if let (Some(line), Some(d)) = (s.line, &s.data) {
                state.velocity = h::velocity(lps, line.d_m);
                state.reynolds = h::reynolds(state.velocity, line.d_m, f);
                let lost_m = h::system_head_m(lps, line, f);
                state.dp_pa = h::pressure_pa(lost_m, f);
                state.volume_l = h::volume_l(line.d_m, line.length_m);
                state.transit_s = h::transit_s(line.d_m, line.length_m, lps);
                head = head.map(|m| m - lost_m);
                let (lo, hi) = d.service.velocity_range();
                if lps > 0.0 && (state.velocity < lo || state.velocity > hi) {
                    let v = state.velocity;
                    self.observe(&s.id, Observation::Velocity { v, lo, hi });
                }
            }
            if left <= 0.0 {
                continue;
            }
            liquid = self.push_through(&s.id, state, left, liquid);
            let lost = match s.fault {
                Some(PipeFault::Leak { pct }) => left * pct / 100.0,
                Some(PipeFault::Rupture) => {
                    self.observe(&s.id, Observation::Rupture);
                    left
                }
                _ => 0.0,
            };
            if lost > 0.0 {
                self.observe(&s.id, Observation::Lost { litres: lost });
                left -= lost;
            }
        }
        (left, liquid)
    }

    fn observe(&mut self, source: &ElementId, what: Observation) {
        self.observed.push(PipeObservation {
            source: source.clone(),
            what,
        });
    }

    /// Golpe de ariete: una línea que corría y se detuvo de golpe en un paso con su bomba aún
    /// en marcha (cerró una válvula o se tapó), por Joukowsky. Se avisa si pasa de la mitad de
    /// la PN. Parar la bomba no cuenta: se frena despacio.
    pub(super) fn water_hammer(&mut self, project: &Project) {
        let before = std::mem::take(&mut self.velocities);
        for c in &project.connections {
            let v = self.pipe_state(&c.id).velocity;
            if v > 0.0 {
                self.velocities.insert(c.id.clone(), v);
            }
            let (Some(prev), Some(d)) = (before.get(&c.id), project.line_data(c)) else {
                continue;
            };
            let pump_on = self.driven.get(&c.id).is_some_and(|p| {
                project
                    .equipment(p)
                    .is_some_and(|e| e.state == brew_core::EquipmentState::On)
            });
            if v > 0.0 || !pump_on {
                continue;
            }
            let surge_bar = h::joukowsky_pa(d.fluid.density, d.wave_speed, *prev) / 1e5;
            if surge_bar > d.pn_bar / 2.0 {
                self.observe(
                    &c.id,
                    Observation::WaterHammer {
                        surge_bar,
                        pn_bar: d.pn_bar,
                    },
                );
            }
        }
        // Congelamiento: la línea con ese problema queda tapada a su punto de congelación.
        let now = self.time_s();
        for c in &project.connections {
            let frozen = c
                .fault
                .is_some_and(|f| f.fault == PipeFault::Freeze && f.active(now));
            if let Some(temp_c) = freezes(c, self.pipe_temp_c(&c.id)).filter(|_| !frozen) {
                self.observe(&c.id, Observation::Frozen { temp_c });
            } else if frozen {
                let temp_c = c
                    .spec
                    .as_ref()
                    .and_then(|s| s.service.freezes_at_c())
                    .unwrap_or(0.0);
                self.observe(&c.id, Observation::Frozen { temp_c });
            }
        }
    }
}
