//! Lo que se configura por proyecto: fallas por equipo (MTBF y MTTR), planes de mantenimiento
//! preventivo, calendarios de turnos, técnicos y tiempo de ciclo ideal para el OEE.

use serde::{Deserialize, Serialize};

use super::{Calendar, Clock, Life};
use crate::id::ElementId;

/// Con qué envejece un equipo hasta fallar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Basis {
    /// Horas de calendario, encendido o no.
    Calendar,
    /// Horas encendido.
    #[default]
    Operating,
    /// Arranques.
    Cycles,
}

impl Basis {
    pub const ALL: [Self; 3] = [Self::Calendar, Self::Operating, Self::Cycles];

    pub fn label(self) -> &'static str {
        match self {
            Self::Calendar => "Tiempo de calendario",
            Self::Operating => "Tiempo de operación",
            Self::Cycles => "Ciclos (arranques)",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Self::Cycles => "ciclos",
            _ => "h",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FailureModel {
    pub equipment_id: ElementId,
    #[serde(default)]
    pub basis: Basis,
    /// Tiempo (o ciclos) entre fallas: su media es el MTBF.
    pub ttf: Life,
    /// Tiempo de reparación en h: su media es el MTTR.
    pub ttr: Life,
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

/// Cuándo toca un mantenimiento preventivo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Trigger {
    /// Cada tantas horas de calendario.
    Calendar { every_h: f64 },
    /// Cada tantas horas encendido.
    RunHours { every_h: f64 },
    /// Cada tantos arranques.
    Cycles { every: u32 },
}

impl Default for Trigger {
    fn default() -> Self {
        Self::Calendar { every_h: 168.0 }
    }
}

impl Trigger {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Calendar { .. } => "calendario",
            Self::RunHours { .. } => "uso",
            Self::Cycles { .. } => "ciclos",
        }
    }

    pub fn amount(&self) -> f64 {
        match *self {
            Self::Calendar { every_h } | Self::RunHours { every_h } => every_h,
            Self::Cycles { every } => f64::from(every),
        }
    }

    pub fn with(kind: &str, amount: f64) -> Self {
        match kind {
            "uso" => Self::RunHours { every_h: amount },
            "ciclos" => Self::Cycles {
                every: amount.max(1.0).round() as u32,
            },
            _ => Self::Calendar { every_h: amount },
        }
    }

    pub fn label(&self) -> String {
        match *self {
            Self::Calendar { every_h } => format!("cada {every_h} h de calendario"),
            Self::RunHours { every_h } => format!("cada {every_h} h de uso"),
            Self::Cycles { every } => format!("cada {every} arranques"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PmPlan {
    pub id: ElementId,
    pub name: String,
    pub equipment_id: ElementId,
    pub trigger: Trigger,
    pub duration_h: f64,
    /// Si detiene el equipo mientras se hace.
    #[serde(default = "yes")]
    pub stops: bool,
    /// Si deja el equipo como nuevo (reinicia el tiempo a la falla).
    #[serde(default = "yes")]
    pub renews: bool,
    #[serde(default = "yes")]
    pub enabled: bool,
}

/// Tiempo de ciclo ideal de un equipo, para el rendimiento del OEE.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdealCycle {
    pub equipment_id: ElementId,
    pub cycle_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Manufacturing {
    /// Día y hora en que empieza la simulación, para los turnos.
    #[serde(default)]
    pub clock: Clock,
    /// Técnicos para reparar y dar mantenimiento; 0 es sin límite (empiezan al momento).
    #[serde(default)]
    pub technicians: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failures: Vec<FailureModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plans: Vec<PmPlan>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calendars: Vec<Calendar>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cycles: Vec<IdealCycle>,
}

impl Manufacturing {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    pub fn failure(&self, id: &ElementId) -> Option<&FailureModel> {
        self.failures.iter().find(|f| &f.equipment_id == id)
    }

    pub fn plan(&self, id: &ElementId) -> Option<&PmPlan> {
        self.plans.iter().find(|p| &p.id == id)
    }

    /// El calendario de un equipo o paso, si sigue uno.
    pub fn calendar_of(&self, id: &ElementId) -> Option<&Calendar> {
        self.calendars.iter().find(|c| c.holds(id))
    }

    /// El calendario de un rol de mano de obra.
    pub fn calendar_of_role(&self, role: &str) -> Option<&Calendar> {
        self.calendars
            .iter()
            .find(|c| c.roles.iter().any(|r| r == role))
    }

    pub fn ideal_cycle_s(&self, id: &ElementId) -> Option<f64> {
        self.cycles
            .iter()
            .find(|c| &c.equipment_id == id)
            .map(|c| c.cycle_s)
            .filter(|s| *s > 0.0)
    }

    /// Siguiente id libre con el prefijo («pm-001», «cal-001»).
    pub fn next_id(&self, prefix: &str) -> ElementId {
        let used = |id: &str| {
            self.plans.iter().any(|p| p.id.0 == id) || self.calendars.iter().any(|c| c.id.0 == id)
        };
        let mut n = 1;
        loop {
            let id = format!("{prefix}-{n:03}");
            if !used(&id) {
                return ElementId::new(id);
            }
            n += 1;
        }
    }
}
