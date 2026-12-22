//! El entorno de las fórmulas en la planta: variables y hojas del proyecto, y las funciones
//! que leen sensores, estadísticas, KPIs, almacén, experimentos, parámetros y circuitos.

use std::cell::OnceCell;

use super::error::ErrorKind;
use super::eval::{Env, Evaluator};
use super::value::{Value, plain};
use crate::plant::Plant;
use crate::project::Project;
use crate::readings::Readings;
use crate::stats::Report;

pub struct PlantEnv<'a> {
    project: &'a Project,
    readings: &'a Readings,
    plant: Option<&'a Plant>,
    report: OnceCell<Report>,
    /// Evalúa tarifas: COSTO y COSTO_LITRO no se permiten (darían una vuelta sin fin).
    costing: bool,
    /// TARIFA dentro de TARIFA: tope para no dar vueltas sin fin.
    depth: std::cell::Cell<u8>,
}

impl<'a> PlantEnv<'a> {
    /// Sin planta: lecturas dadas, configuración, almacén y experimentos; lo de la corrida es
    /// #N/A.
    pub fn of_project(project: &'a Project, readings: &'a Readings) -> Self {
        Self {
            project,
            readings,
            plant: None,
            report: OnceCell::new(),
            costing: false,
            depth: Default::default(),
        }
    }

    pub(super) fn plant_ref(&self) -> Option<&'a Plant> {
        self.plant
    }

    pub(super) fn project_ref(&self) -> &'a Project {
        self.project
    }

    pub(super) fn is_costing(&self) -> bool {
        self.costing
    }

    pub(super) fn depth(&self) -> &std::cell::Cell<u8> {
        &self.depth
    }

    /// Para las tarifas de los costos (ADR 0011).
    pub fn for_costs(plant: &'a Plant) -> Self {
        Self {
            costing: true,
            ..plant.formula_env()
        }
    }
}

impl Plant {
    pub fn formula_env(&self) -> PlantEnv<'_> {
        PlantEnv {
            project: &self.project,
            readings: self.readings(),
            plant: Some(self),
            report: OnceCell::new(),
            costing: false,
            depth: Default::default(),
        }
    }

    /// Evalúa una fórmula con la planta como está ahora.
    pub fn evaluate(&self, src: &str) -> Value {
        Evaluator::new(&self.formula_env()).formula(src, None)
    }
}

fn text(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::Text(t) => Some(t.clone()),
        Value::Num(n) => Some(plain(*n)),
        _ => None,
    }
}

fn na(why: impl Into<String>) -> Value {
    Value::err(ErrorKind::NotAvailable, why)
}

fn unknown(why: impl Into<String>) -> Value {
    Value::err(ErrorKind::Name, why)
}

fn opt(v: Option<f64>, why: &str) -> Value {
    v.map_or_else(|| na(why), Value::num)
}

impl Env for PlantEnv<'_> {
    fn variable(&self, name: &str) -> Option<String> {
        self.project.formulas.variable(name).map(|f| f.expr.clone())
    }

    fn cell(&self, sheet: &str, col: u32, row: u32) -> Option<String> {
        self.project
            .formulas
            .sheet(sheet)?
            .get(col, row)
            .map(str::to_string)
    }

    fn has_sheet(&self, sheet: &str) -> bool {
        self.project.formulas.sheet(sheet).is_some()
    }

    fn system(&self, name: &str, args: &[Value]) -> Option<Value> {
        let a0 = text(args.first());
        let a1 = text(args.get(1));
        if matches!(name, "COST" | "COST_PER_LITER") {
            return Some(self.cost(name, a0.as_deref(), a1.as_deref()));
        }
        let Some(a0) = a0 else {
            return Some(Value::err(
                ErrorKind::Value,
                format!("{name} pide un nombre entre comillas"),
            ));
        };
        Some(match name {
            "TAG" => self.tag(&a0, a1.as_deref()),
            "KPI" => self.kpi(&a0),
            "STAT" => match self.plant {
                Some(p) => {
                    let r = self.report.get_or_init(|| crate::stats::report(p, None));
                    opt(r.value(&a0), &format!("no hay la estadística «{a0}»"))
                }
                None => na("las estadísticas son de la simulación en marcha"),
            },
            "STOCK" => {
                let inv = &self.project.inventory;
                match inv.materials.iter().find(|m| {
                    m.code.eq_ignore_ascii_case(&a0) || m.name.to_lowercase() == a0.to_lowercase()
                }) {
                    Some(m) => Value::num(inv.available_of(&m.id)),
                    None => unknown(format!("no hay el material «{a0}»")),
                }
            }
            "RUN" | "REPLICAS" => self.experiment(name, &a0, args.get(1)),
            "PARAM" => self.param(&a0),
            "ELECTRIC_LOAD" => self.circuit(&a0, a1.as_deref()),
            "RATE" => self.rate(&a0),
            _ => return None,
        })
    }
}

impl PlantEnv<'_> {
    fn tag(&self, tag: &str, mode: Option<&str>) -> Value {
        let Some(s) = self
            .project
            .sensors
            .iter()
            .find(|s| s.tag.eq_ignore_ascii_case(tag))
        else {
            return unknown(format!("no hay el sensor «{tag}»"));
        };
        let mode = mode.map(super::docs::fold);
        match mode.as_deref() {
            None | Some("ACTUAL" | "CURRENT") => opt(
                self.readings.get(&s.id).copied(),
                &format!("{tag} sin lectura"),
            ),
            Some(m @ ("PROMEDIO" | "MEAN" | "AVERAGE" | "MIN" | "MINIMO" | "MAX" | "MAXIMO")) => {
                let Some(st) = self
                    .plant
                    .and_then(|p| p.stats().sensors.get(&s.id))
                    .filter(|st| st.time_s > 0.0)
                else {
                    return na(format!("{tag} sin lecturas en la corrida"));
                };
                Value::num(match m {
                    "MIN" | "MINIMO" => st.min,
                    "MAX" | "MAXIMO" => st.max,
                    _ => st.mean(),
                })
            }
            Some(other) => Value::err(
                ErrorKind::Value,
                format!("«{other}»: usa actual, promedio, min o max"),
            ),
        }
    }

    fn kpi(&self, name: &str) -> Value {
        let Some(p) = self.plant else {
            return na("los KPI son de la simulación en marcha");
        };
        let batches = &self.project.batches;
        let Some(b) = batches
            .iter()
            .rev()
            .find(|b| b.status == crate::production::BatchStatus::Open)
            .or(batches.last())
        else {
            return na("no hay lotes de producción");
        };
        let Some(k) = b.kpis.clone().or_else(|| p.kpis(&b.id)) else {
            return na(format!("el lote {} no tiene KPI", b.code));
        };
        let why = format!("el lote {} aún no tiene ese dato", b.code);
        match super::docs::fold(name).as_str() {
            "RENDIMIENTO" | "YIELD" => opt(k.yield_pct, &why),
            "EFICIENCIA" | "EFFICIENCY" => opt(k.mash_efficiency_pct, &why),
            "ENERGIA" | "ENERGY" => Value::num(k.energy_kwh),
            "LITROS" | "LITERS" => opt(k.liters, &why),
            "ESPERADOS" | "EXPECTED" => Value::num(k.expected_l),
            "ALERTAS" | "ALERTS" => Value::num(k.alerts as f64),
            _ => unknown(format!(
                "no hay el KPI «{name}»: rendimiento, eficiencia, energia, litros, esperados o alertas"
            )),
        }
    }

    fn experiment(&self, name: &str, key: &str, var: Option<&Value>) -> Value {
        let ex = &self.project.experiments;
        let run = if name == "RUN" {
            ex.runs.iter().find(|r| r.id.0.eq_ignore_ascii_case(key))
        } else {
            ex.by_name(key).and_then(|e| ex.runs_of(&e.id).next())
        };
        let Some(run) = run else {
            return unknown(format!("no hay corridas de «{key}»"));
        };
        let col = match var {
            Some(Value::Num(n)) if *n >= 1.0 => Some(*n as usize - 1),
            Some(v) => text(Some(v)).and_then(|t| {
                run.experiment
                    .responses
                    .iter()
                    .position(|r| r.label(self.project).to_lowercase() == t.to_lowercase())
            }),
            None => Some(0),
        };
        let Some(col) = col.filter(|c| *c < run.experiment.responses.len()) else {
            return unknown("esa variable no está en la corrida");
        };
        if name == "RUN" {
            return run
                .summary
                .get(col)
                .filter(|s| s.n > 0)
                .map_or_else(|| na("la variable no se midió"), |s| Value::num(s.mean));
        }
        Value::List(
            run.values
                .iter()
                .filter_map(|r| r.get(col).copied().flatten())
                .map(Value::Num)
                .collect(),
        )
    }

    fn param(&self, name: &str) -> Value {
        let s = &self.project.settings.simulation;
        let run = |f: fn(&Plant) -> f64| {
            self.plant
                .map_or_else(|| na("es de la simulación en marcha"), |p| Value::num(f(p)))
        };
        match super::docs::fold(name).as_str() {
            "AMBIENTE" | "AMBIENT" => Value::num(s.ambient_c),
            "PASO" | "DT" => Value::num(s.dt_s),
            "SEMILLA" | "SEED" => Value::num(s.seed as f64),
            "VELOCIDAD" | "SPEED" => Value::num(f64::from(s.speed)),
            "TIEMPO" | "TIME" => run(|p| p.sim_time_s),
            "ETAPA" | "STAGE" => run(|p| f64::from(p.stage.0)),
            "TIEMPO_ETAPA" | "STAGE_TIME" => run(Plant::stage_elapsed_s),
            _ => unknown(format!(
                "no hay el parámetro «{name}»: ambiente, paso, semilla, velocidad, tiempo, etapa o tiempo_etapa"
            )),
        }
    }

    fn circuit(&self, key: &str, what: Option<&str>) -> Value {
        let p = self.project;
        let Some(c) = p
            .electrical
            .circuits
            .iter()
            .find(|c| c.tag.eq_ignore_ascii_case(key) || c.id.0.eq_ignore_ascii_case(key))
        else {
            return unknown(format!("no hay el circuito «{key}»"));
        };
        let l = crate::electrical::load(p, c, true);
        match what.map(super::docs::fold).as_deref() {
            None | Some("CORRIENTE" | "CURRENT") => Value::num(l.current_a),
            Some("POTENCIA" | "POWER") => Value::num(l.power_w),
            Some("CAIDA" | "DROP") => Value::num(l.drop_pct),
            Some("USO" | "USE") => Value::num(l.use_pct),
            Some(o) => Value::err(
                ErrorKind::Value,
                format!("«{o}»: usa corriente, potencia, caida o uso"),
            ),
        }
    }
}
