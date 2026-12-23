//! Costea la corrida (desde el último reinicio de las estadísticas) o un lote de producción.
//! Las tarifas se evalúan con la planta como está; las que fallan valen cero y quedan en
//! `problems`.

use super::{Concept, CostLine, CostReport, CostSettings, Period, Rate};
use crate::formula::{Evaluator, PlantEnv};
use crate::id::ElementId;
use crate::materials::{Inventory, Lot, MovementKind};
use crate::plant::Plant;
use crate::stats::{Category, report};

/// El reporte a medio armar, con el evaluador de las tarifas.
pub(super) struct Ctx<'a> {
    ev: Evaluator<'a>,
    s: &'a CostSettings,
    out: CostReport,
}

impl Ctx<'_> {
    fn rate(&mut self, what: &str, r: &Rate) -> f64 {
        match r.eval(&mut self.ev) {
            Ok(v) => v,
            Err(e) => {
                self.out.problems.push(format!("{what}: {e}"));
                0.0
            }
        }
    }

    pub(super) fn line(
        &mut self,
        concept: Concept,
        subject: impl Into<String>,
        amount: f64,
        detail: String,
    ) {
        if amount != 0.0 && amount.is_finite() {
            self.out.lines.push(CostLine {
                concept,
                subject: subject.into(),
                amount,
                detail,
            });
        }
    }

    pub(super) fn money(&self, v: f64) -> String {
        self.s.currency.format(v)
    }

    /// Precio por unidad de un lote: el de la factura o el estándar del material.
    fn unit_cost(&mut self, inv: &Inventory, lot: &Lot) -> f64 {
        if let Some(c) = lot.unit_cost {
            return c;
        }
        let name = inv
            .material(&lot.material_id)
            .map_or(lot.material_id.0.clone(), |m| m.name.clone());
        match self.s.standard(&lot.material_id) {
            Some(r) => {
                let r = r.clone();
                self.rate(&format!("costo estándar de {name}"), &r)
            }
            None => {
                let why = format!(
                    "{name} no tiene precio en el lote {} ni costo estándar",
                    lot.id
                );
                if !self.out.problems.contains(&why) {
                    self.out.problems.push(why);
                }
                0.0
            }
        }
    }

    /// Consumos (y mermas registradas) que pasan `keep`, valorizados por lote.
    /// Botellas que entraron como producto terminado y las cajas completas que hacen.
    fn packaged(&mut self, plant: &Plant, keep: impl Fn(&crate::materials::Movement) -> bool) {
        let inv = &plant.project.inventory;
        let bottles: f64 = inv
            .movements()
            .iter()
            .filter(|m| m.kind == MovementKind::Receipt && keep(m))
            .filter(|m| inv.lot(&m.lot_id).is_some_and(|l| l.batch_id.is_some()))
            .map(|m| m.quantity)
            .sum();
        let k = &plant.project.packaging;
        let packs = k
            .stations
            .iter()
            .any(|s| s.role == crate::packaging::Role::CasePacker);
        self.out.bottles = bottles;
        self.out.cases = if packs {
            (bottles / f64::from(k.case_size.max(1))).floor()
        } else {
            0.0
        };
    }

    fn materials(&mut self, inv: &Inventory, keep: impl Fn(&crate::materials::Movement) -> bool) {
        let mut used: Vec<(ElementId, f64, f64)> = Vec::new();
        let mut lost = 0.0;
        for m in inv.movements().iter().filter(|m| keep(m)) {
            let Some(lot) = inv.lot(&m.lot_id) else {
                continue;
            };
            let price = self.unit_cost(inv, lot);
            match m.kind {
                MovementKind::Consumption => {
                    match used.iter_mut().find(|u| u.0 == lot.material_id) {
                        Some(u) => {
                            u.1 += m.quantity;
                            u.2 += m.quantity * price;
                        }
                        None => {
                            used.push((lot.material_id.clone(), m.quantity, m.quantity * price))
                        }
                    }
                }
                MovementKind::Adjustment if m.quantity < 0.0 => lost += -m.quantity * price,
                _ => {}
            }
        }
        for (id, q, amount) in used {
            let (name, unit) = inv
                .material(&id)
                .map_or((id.0.clone(), ""), |m| (m.name.clone(), m.unit.symbol()));
            let detail = format!(
                "{} {unit} · {} por {unit}",
                crate::formula::plain(round3(q)),
                self.money(if q > 0.0 { amount / q } else { 0.0 })
            );
            self.line(Concept::Materials, name, amount, detail);
        }
        let total = self.out.of(Concept::Materials);
        let pct = self.s.scrap_pct.clone();
        let pct = self.rate("merma", &pct);
        self.line(
            Concept::Scrap,
            "Merma estándar",
            total * pct / 100.0,
            format!("{pct} % de los materiales"),
        );
        self.line(
            Concept::Scrap,
            "Ajustes negativos",
            lost,
            "mermas registradas en el almacén".into(),
        );
    }

    /// `shift` da las horas en turno de un rol con calendario (ADR 0012).
    fn labor(&mut self, hours: f64, shift: impl Fn(&str) -> Option<f64>) {
        for l in &self.s.labor {
            let who = if l.role.is_empty() {
                "Operadores"
            } else {
                &l.role
            };
            let hours = shift(&l.role).unwrap_or(hours);
            let n = self.rate(&format!("{who}: operadores"), &l.operators);
            let per = self.rate(&format!("{who}: costo por hora"), &l.per_hour);
            let extra = self.rate(&format!("{who}: recargo"), &l.surcharge_pct);
            let amount = n * per * (1.0 + extra / 100.0) * hours;
            let detail = format!(
                "{n} × {} por h × {:.2} h + {extra} %",
                self.money(per),
                hours
            );
            self.line(Concept::Labor, who.to_string(), amount, detail);
        }
    }

    fn maintenance(&mut self, failures: u32, repair_h: f64, pm_h: f64) {
        let tech = self.s.technician_per_h.clone();
        let tech = self.rate("hora de técnico", &tech);
        let part = self.s.per_failure.clone();
        let part = self.rate("refacciones por falla", &part);
        let detail = format!("{repair_h:.2} h × {}", self.money(tech));
        self.line(
            Concept::Maintenance,
            "Reparaciones",
            repair_h * tech,
            detail,
        );
        let detail = format!("{pm_h:.2} h × {}", self.money(tech));
        self.line(Concept::Maintenance, "Preventivo", pm_h * tech, detail);
        let detail = format!("{failures} × {}", self.money(part));
        self.line(
            Concept::Maintenance,
            "Refacciones",
            f64::from(failures) * part,
            detail,
        );
    }

    fn services(&mut self, hours: f64, batches: f64) {
        for sv in &self.s.services {
            let price = self.rate(&format!("{}: precio", sv.name), &sv.price);
            let pb = self.rate(&format!("{}: por lote", sv.name), &sv.per_batch);
            let ph = self.rate(&format!("{}: por hora", sv.name), &sv.per_hour);
            let q = pb * batches + ph * hours;
            let detail = format!(
                "{} {} × {}",
                crate::formula::plain(round3(q)),
                sv.unit,
                self.money(price)
            );
            self.line(Concept::Services, sv.name.clone(), q * price, detail);
        }
    }

    fn overheads(&mut self, hours: f64) {
        for o in &self.s.overheads {
            let amount = self.rate(&o.name, &o.amount);
            let detail = format!(
                "{} {} × {:.2} h / {} h",
                self.money(amount),
                o.every.label(),
                hours,
                o.every.hours()
            );
            self.line(
                Concept::Overhead,
                o.name.clone(),
                amount * hours / o.every.hours(),
                detail,
            );
        }
    }

    /// Un recurso: horas ocupado y ocioso y veces usado.
    fn resource(&mut self, id: &ElementId, name: &str, busy_h: f64, idle_h: f64, uses: f64) {
        let r = self.s.resource(id).clone();
        let b = self.rate(&format!("{name}: ocupado"), &r.busy_per_h);
        let i = self.rate(&format!("{name}: ocioso"), &r.idle_per_h);
        let u = self.rate(&format!("{name}: por uso"), &r.per_use);
        let detail = |h: f64, p: f64, s: &Self| format!("{h:.2} h × {}", s.money(p));
        let (db, di) = (detail(busy_h, b, self), detail(idle_h, i, self));
        self.line(Concept::ResourceBusy, name, busy_h * b, db);
        self.line(Concept::ResourceIdle, name, idle_h * i, di);
        let du = format!("{uses} × {}", self.money(u));
        self.line(Concept::ResourceUse, name, uses * u, du);
    }

    /// Energía por periodo con su tarifa y el cargo por demanda prorrateado al mes.
    fn energy(&mut self, wh: [f64; 3], peak_w: f64, hours: f64) {
        let e = self.s.energy.clone();
        for p in Period::ALL {
            let kwh = wh[p as usize] / 1000.0;
            if kwh == 0.0 {
                continue;
            }
            let price = self.rate(&format!("energía {}", p.label()), e.rate(p));
            let subject = if e.by_period {
                format!("Energía {}", p.label().to_lowercase())
            } else {
                "Energía".into()
            };
            let detail = format!("{kwh:.3} kWh × {}", self.money(price));
            self.line(Concept::Energy, subject, kwh * price, detail);
        }
        let d = self.rate("cargo por demanda", &e.demand_per_kw);
        let kw = peak_w / 1000.0;
        let detail = format!(
            "{kw:.2} kW × {} al mes × {hours:.2} h / 730 h",
            self.money(d)
        );
        self.line(
            Concept::Energy,
            "Demanda máxima",
            kw * d * hours / 730.0,
            detail,
        );
    }
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn start<'a>(plant: &'a Plant, env: &'a PlantEnv<'a>, scope: String) -> Ctx<'a> {
    let s = &plant.project.costs;
    Ctx {
        ev: Evaluator::new(env),
        s,
        out: CostReport {
            currency: s.currency.clone(),
            scope,
            ..CostReport::default()
        },
    }
}

/// La corrida desde el arranque o el último reinicio de las estadísticas.
pub fn run_cost(plant: &Plant) -> CostReport {
    let st = plant.stats();
    let hours = st.time_s / 3600.0;
    let from = plant.sim_time_s - st.time_s;
    let env = PlantEnv::for_costs(plant);
    let mut c = start(plant, &env, "Corrida".into());
    let p = &plant.project;
    c.out.hours = hours;
    c.materials(&p.inventory, |m| m.sim_time_s >= from);
    c.packaged(plant, |m| m.sim_time_s >= from);
    c.energy(st.energy_wh, st.peak_w, hours);
    let now = plant.sim_time_s;
    c.labor(hours, |role| on_shift(plant, role, from, now));
    let batches: Vec<_> = p.batches.iter().filter(|b| b.started_s >= from).collect();
    c.out.batches = batches.len();
    c.out.liters = batches
        .iter()
        .filter_map(|b| plant.kpis(&b.id))
        .map(|k| k.liters.unwrap_or(k.expected_l))
        .sum();
    c.services(hours, batches.len() as f64);
    c.overheads(hours);
    let r = report(plant, None);
    let value = |key: String| r.value(&key).unwrap_or(0.0);
    let resources: Vec<(String, String)> = r
        .of(Category::Resources)
        .filter(|row| row.key.ends_with("/uso"))
        .map(|row| {
            (
                row.key
                    .trim_start_matches("rec/")
                    .trim_end_matches("/uso")
                    .to_string(),
                row.subject.clone(),
            )
        })
        .collect();
    for (id, name) in resources {
        let busy = value(format!("rec/{id}/uso")) / 100.0 * hours;
        let uses = value(format!("rec/{id}/arranques")) + value(format!("rec/{id}/veces"));
        c.resource(
            &ElementId::new(id),
            &name,
            busy,
            (hours - busy).max(0.0),
            uses,
        );
    }
    let wait = c.s.wait_per_h.clone();
    let wait = c.rate("espera de entidades", &wait);
    let per_h = c.s.entity_per_h.clone();
    let per_h = c.rate("costo por hora de entidad", &per_h);
    let kinds: Vec<String> = r
        .of(Category::Entities)
        .filter(|row| row.key.ends_with("/salidas"))
        .map(|row| row.subject.clone())
        .collect();
    for kind in kinds {
        let k = |m: &str| value(format!("ent/{kind}/{m}"));
        let exits = k("salidas");
        let queue_h = k("cola") * exits / 3600.0;
        c.line(
            Concept::Waiting,
            kind.clone(),
            queue_h * wait,
            format!("{queue_h:.2} h en cola × {}", c.money(wait)),
        );
        let va_h = k("va") * exits / 3600.0;
        let nva_h = ["nva", "transfer", "espera", "otro"]
            .iter()
            .map(|m| k(m))
            .sum::<f64>()
            * exits
            / 3600.0;
        c.out.value_added += va_h * per_h;
        c.out.non_value_added += nva_h * per_h;
        c.line(
            Concept::EntityTime,
            kind,
            (va_h + nva_h) * per_h,
            format!("{:.2} h × {}", va_h + nva_h, c.money(per_h)),
        );
    }
    let (failures, repair_h, pm_h) = plant.manufacturing().totals();
    c.maintenance(failures, repair_h, pm_h);
    super::inventory::inventory(&mut c, plant, hours);
    super::transport::transport(&mut c, plant);
    c.out
}

/// Horas en turno de un rol con calendario entre `from_s` y `to_s`.
fn on_shift(plant: &Plant, role: &str, from_s: f64, to_s: f64) -> Option<f64> {
    let m = &plant.project.manufacturing;
    m.calendar_of_role(role)
        .map(|c| c.hours_on(&m.clock, from_s, to_s))
}

/// Un lote de producción, con lo medido hasta ahora o hasta su cierre.
pub fn batch_cost(plant: &Plant, batch_id: &ElementId) -> Option<CostReport> {
    let p = &plant.project;
    let b = p.batch(batch_id)?;
    let k = plant.kpis(batch_id)?;
    let span_s = (b.ended_s.unwrap_or(plant.sim_time_s) - b.started_s).max(0.0);
    let hours = span_s / 3600.0;
    let env = PlantEnv::for_costs(plant);
    let mut c = start(plant, &env, b.code.clone());
    c.out.hours = hours;
    c.out.batches = 1;
    c.out.liters = k.liters.unwrap_or(k.expected_l);
    c.materials(&p.inventory, |m| m.batch_id.as_ref() == Some(batch_id));
    c.packaged(plant, |m| m.batch_id.as_ref() == Some(batch_id));
    c.out.lines.retain(|l| l.subject != "Ajustes negativos");
    // El lote no guarda su energía por periodo: se reparte como la de la corrida.
    let st = plant.stats();
    let run_kwh: f64 = st.energy_wh.iter().sum::<f64>() / 1000.0;
    let wh = if run_kwh > 0.0 {
        st.energy_wh.map(|w| w / run_kwh * k.energy_kwh)
    } else {
        [k.energy_kwh * 1000.0, 0.0, 0.0]
    };
    c.energy(wh, st.peak_w, hours);
    let to = b.ended_s.unwrap_or(plant.sim_time_s);
    c.labor(hours, |role| on_shift(plant, role, b.started_s, to));
    c.services(hours, 1.0);
    c.overheads(hours);
    for e in &p.equipment {
        let on = k.on_time.iter().find(|o| o.equipment_id == e.id);
        let busy = on.map_or(0.0, |o| o.seconds) / 3600.0;
        let uses = on.map_or(0.0, |o| f64::from(o.starts));
        c.resource(&e.id, &e.tag, busy, (hours - busy).max(0.0), uses);
    }
    Some(c.out)
}

/// El lote abierto, o el último.
pub fn current_batch(plant: &Plant) -> Option<ElementId> {
    let batches = &plant.project.batches;
    batches
        .iter()
        .rev()
        .find(|b| b.status == crate::production::BatchStatus::Open)
        .or(batches.last())
        .map(|b| b.id.clone())
}

/// Un lote por código (B-0001) o id.
pub fn find_batch(plant: &Plant, code: &str) -> Option<ElementId> {
    plant
        .project
        .batches
        .iter()
        .find(|b| b.code.eq_ignore_ascii_case(code) || b.id.0 == code)
        .map(|b| b.id.clone())
}
