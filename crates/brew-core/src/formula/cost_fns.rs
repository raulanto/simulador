//! COSTO, COSTO_LITRO y TARIFA (ADR 0011): leen el costeo de la corrida o de un lote y las
//! tarifas de la configuración.

use super::error::ErrorKind;
use super::system::PlantEnv;
use super::value::Value;
use crate::cost::{self, Concept, CostReport, Rate};

impl PlantEnv<'_> {
    fn report_for(&self, batch: Option<&str>) -> Result<CostReport, Value> {
        let Some(p) = self.plant_ref() else {
            return Err(Value::err(
                ErrorKind::NotAvailable,
                "los costos son de la simulación en marcha",
            ));
        };
        match batch {
            None => Ok(cost::run_cost(p)),
            Some(code) => {
                let id = if super::docs::fold(code) == "LOTE" {
                    cost::current_batch(p)
                } else {
                    cost::find_batch(p, code)
                };
                id.and_then(|id| cost::batch_cost(p, &id)).ok_or_else(|| {
                    Value::err(ErrorKind::NotAvailable, format!("no hay el lote «{code}»"))
                })
            }
        }
    }

    pub(super) fn cost(&self, name: &str, a0: Option<&str>, a1: Option<&str>) -> Value {
        if self.is_costing() {
            return Value::err(
                ErrorKind::Cycle,
                "una tarifa no puede usar COSTO ni COSTO_LITRO",
            );
        }
        if name == "COST_PER_LITER" {
            return match self.report_for(a0) {
                Ok(r) => r.per_liter().map_or_else(
                    || Value::err(ErrorKind::Div0, "todavía no hay litros"),
                    Value::num,
                ),
                Err(e) => e,
            };
        }
        // COSTO("lote") es el total del lote; COSTO(concepto; lote) su concepto.
        let (what, batch) = match (a0, a1) {
            (Some(a), None) if super::docs::fold(a) == "LOTE" => ("total", Some(a)),
            (a, b) => (a.unwrap_or("total"), b),
        };
        let r = match self.report_for(batch) {
            Ok(r) => r,
            Err(e) => return e,
        };
        match super::docs::fold(what).as_str() {
            "TOTAL" => Value::num(r.total()),
            _ => match Concept::from_key(what) {
                Some(c) => Value::num(r.of(c)),
                None => Value::err(
                    ErrorKind::Value,
                    format!("«{what}» no es un concepto de costo"),
                ),
            },
        }
    }

    pub(super) fn rate(&self, name: &str) -> Value {
        let s = &self.project_ref().costs;
        let e = &s.energy;
        let key = super::docs::fold(name);
        let found: Option<&Rate> = match key.as_str() {
            "ENERGIA" | "ENERGY" | "BASE" => Some(&e.per_kwh),
            "INTERMEDIA" | "MID" => Some(&e.mid_per_kwh),
            "PUNTA" | "PEAK" => Some(&e.peak_per_kwh),
            "DEMANDA" | "DEMAND" => Some(&e.demand_per_kw),
            "MERMA" | "SCRAP" => Some(&s.scrap_pct),
            "ESPERA" | "WAIT" => Some(&s.wait_per_h),
            "ENTIDAD" | "ENTITY" => Some(&s.entity_per_h),
            "TECNICO" | "TECHNICIAN" => Some(&s.technician_per_h),
            "FALLA" | "FAILURE" => Some(&s.per_failure),
            _ => s
                .labor
                .iter()
                .find(|l| super::docs::fold(&l.role) == key)
                .map(|l| &l.per_hour)
                .or_else(|| {
                    s.services
                        .iter()
                        .find(|x| super::docs::fold(&x.name) == key)
                        .map(|x| &x.price)
                })
                .or_else(|| {
                    s.overheads
                        .iter()
                        .find(|x| super::docs::fold(&x.name) == key)
                        .map(|x| &x.amount)
                })
                .or_else(|| {
                    let eq = self
                        .project_ref()
                        .equipment
                        .iter()
                        .find(|q| super::docs::fold(&q.tag) == key)?;
                    Some(&s.resource(&eq.id).busy_per_h)
                }),
        };
        match found {
            Some(Rate::Value(v)) => Value::num(*v),
            // Una tarifa con fórmula se evalúa aquí mismo, con el mismo entorno.
            Some(Rate::Formula(f)) => {
                let d = self.depth();
                if d.get() >= 8 {
                    return Value::err(
                        ErrorKind::Cycle,
                        format!("la tarifa «{name}» se usa a sí misma"),
                    );
                }
                d.set(d.get() + 1);
                let v = super::eval::Evaluator::new(self).formula(f, None);
                d.set(d.get() - 1);
                v
            }
            None => Value::err(ErrorKind::Name, format!("no hay la tarifa «{name}»")),
        }
    }
}
