//! Condiciones declarativas: las usan los interbloqueos, las etapas y los pasos de secuencia.

use serde::{Deserialize, Serialize};

use crate::equipment::EquipmentState;
use crate::id::ElementId;
use crate::project::Project;
use crate::readings::Readings;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Condition {
    SensorAtLeast {
        sensor_id: ElementId,
        value: f64,
    },
    SensorAtMost {
        sensor_id: ElementId,
        value: f64,
    },
    EquipmentIs {
        equipment_id: ElementId,
        state: EquipmentState,
    },
    /// Tiempo en la etapa o en el paso actual, en s. En un interbloqueo nunca se cumple.
    ElapsedAtLeast {
        seconds: f64,
    },
    NoEquipmentFault,
    SequenceRunning,
    /// Fórmula que debe dar VERDADERO (o un número distinto de cero), ADR 0010.
    Formula {
        expr: String,
    },
}

/// Con qué se evalúa una condición.
pub struct Context<'a> {
    pub project: &'a Project,
    pub readings: &'a Readings,
    pub elapsed_s: f64,
    pub sequence_running: bool,
    /// Con la planta, una fórmula lee también estadísticas, KPI y el tiempo de la corrida.
    pub plant: Option<&'a crate::plant::Plant>,
}

impl Condition {
    pub fn sensor(&self) -> Option<&ElementId> {
        match self {
            Self::SensorAtLeast { sensor_id, .. } | Self::SensorAtMost { sensor_id, .. } => {
                Some(sensor_id)
            }
            _ => None,
        }
    }

    /// El valor con que se compara un sensor.
    pub fn value(&self) -> Option<f64> {
        match self {
            Self::SensorAtLeast { value, .. } | Self::SensorAtMost { value, .. } => Some(*value),
            _ => None,
        }
    }

    /// El texto de la fórmula, si es una.
    pub fn formula(&self) -> Option<&str> {
        match self {
            Self::Formula { expr } => Some(expr),
            _ => None,
        }
    }

    pub fn equipment(&self) -> Option<&ElementId> {
        match self {
            Self::EquipmentIs { equipment_id, .. } => Some(equipment_id),
            _ => None,
        }
    }

    /// `Err` dice por qué no se cumple, en español.
    pub fn check(&self, ctx: &Context) -> Result<(), String> {
        match self {
            Self::SensorAtLeast { sensor_id, value } => {
                sensor_cmp(ctx, sensor_id, *value, "≥", |v| v >= *value)
            }
            Self::SensorAtMost { sensor_id, value } => {
                sensor_cmp(ctx, sensor_id, *value, "≤", |v| v <= *value)
            }
            Self::EquipmentIs {
                equipment_id,
                state,
            } => match ctx.project.equipment(equipment_id) {
                Some(e) if e.state == *state => Ok(()),
                Some(e) => Err(format!(
                    "{} está «{}», requiere «{}»",
                    e.tag,
                    e.state.label(),
                    state.label()
                )),
                None => Err(format!("equipo inexistente: {equipment_id}")),
            },
            Self::ElapsedAtLeast { seconds } if ctx.elapsed_s >= *seconds => Ok(()),
            Self::ElapsedAtLeast { seconds } => Err(format!(
                "faltan {:.0} s de {:.0} s",
                seconds - ctx.elapsed_s,
                seconds
            )),
            Self::NoEquipmentFault => match ctx
                .project
                .equipment
                .iter()
                .find(|e| e.state == EquipmentState::Fault)
            {
                Some(e) => Err(format!("{} está en falla", e.tag)),
                None => Ok(()),
            },
            Self::SequenceRunning if ctx.sequence_running => Ok(()),
            Self::SequenceRunning => Err("no hay una secuencia en marcha".into()),
            Self::Formula { expr } => {
                use crate::formula::{Evaluator, PlantEnv};
                let env = match ctx.plant {
                    Some(p) => p.formula_env(),
                    None => PlantEnv::of_project(ctx.project, ctx.readings),
                };
                match Evaluator::new(&env).formula(expr, None).as_bool() {
                    Ok(true) => Ok(()),
                    Ok(false) => Err(format!("{} es FALSO", expr.trim_start_matches('='))),
                    Err(e) => Err(format!("{}: {e}", expr.trim_start_matches('='))),
                }
            }
        }
    }
}

fn sensor_cmp(
    ctx: &Context,
    id: &ElementId,
    limit: f64,
    op: &str,
    ok: impl Fn(f64) -> bool,
) -> Result<(), String> {
    let sensor = ctx.project.sensor(id);
    let tag = sensor.map_or(id.0.as_str(), |s| s.tag.as_str());
    let unit = sensor.map_or("", |s| s.unit.symbol());
    match ctx.readings.get(id) {
        Some(v) if ok(*v) => Ok(()),
        Some(v) => Err(format!(
            "{tag} = {v:.1} {unit}, requiere {op} {limit} {unit}"
        )),
        None => Err(format!("sin lectura de {tag}")),
    }
}

/// Todas deben cumplirse; devuelve el primer motivo que falla.
pub fn check_all(conditions: &[Condition], ctx: &Context) -> Result<(), String> {
    conditions.iter().try_for_each(|c| c.check(ctx))
}

/// Cuántas se cumplen, de cuántas.
pub fn count_met(conditions: &[Condition], ctx: &Context) -> (usize, usize) {
    let met = conditions.iter().filter(|c| c.check(ctx).is_ok()).count();
    (met, conditions.len())
}

impl Condition {
    /// La condición en palabras, con etiquetas y unidades.
    pub fn describe(&self, project: &Project) -> String {
        let sensor = |id: &ElementId| {
            project
                .sensor(id)
                .map_or((id.0.clone(), ""), |s| (s.tag.clone(), s.unit.symbol()))
        };
        match self {
            Self::SensorAtLeast { sensor_id, value } => {
                let (tag, unit) = sensor(sensor_id);
                format!("{tag} ≥ {value} {unit}")
            }
            Self::SensorAtMost { sensor_id, value } => {
                let (tag, unit) = sensor(sensor_id);
                format!("{tag} ≤ {value} {unit}")
            }
            Self::EquipmentIs {
                equipment_id,
                state,
            } => {
                let tag = project
                    .equipment(equipment_id)
                    .map_or(equipment_id.0.as_str(), |e| e.tag.as_str());
                format!("{tag} {}", state.label().to_lowercase())
            }
            Self::ElapsedAtLeast { seconds } => format!("{seconds:.0} s transcurridos"),
            Self::NoEquipmentFault => "ningún equipo en falla".into(),
            Self::SequenceRunning => "secuencia en marcha".into(),
            Self::Formula { expr } => format!("fórmula {}", expr.trim_start_matches('=')),
        }
    }
}
