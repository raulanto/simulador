//! El modelo de costos del proyecto (esquema 22, ADR 0011): moneda, recursos al estilo Arena,
//! mano de obra, energía con horario, servicios, indirectos, costos estándar, merma y costo de
//! las entidades. Cada tarifa es un número o una fórmula (`Rate`).

use serde::{Deserialize, Serialize};

use super::Rate;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Currency {
    /// Código ISO 4217, por ejemplo `MXN`.
    pub code: String,
    pub symbol: String,
    pub decimals: u8,
}

impl Default for Currency {
    fn default() -> Self {
        Self {
            code: "MXN".into(),
            symbol: "$".into(),
            decimals: 2,
        }
    }
}

impl Currency {
    /// Como en es-MX: `$1,234.56 MXN`, con el signo menos adelante.
    pub fn format(&self, v: f64) -> String {
        let d = usize::from(self.decimals.min(6));
        let raw = format!("{:.d$}", v.abs());
        let (int, frac) = raw.split_once('.').unwrap_or((&raw, ""));
        let mut grouped = String::new();
        for (i, c) in int.chars().enumerate() {
            if i > 0 && (int.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(c);
        }
        let sign = if v < 0.0 && raw.chars().any(|c| c.is_ascii_digit() && c != '0') {
            "-"
        } else {
            ""
        };
        let frac = if frac.is_empty() {
            String::new()
        } else {
            format!(".{frac}")
        };
        format!("{sign}{}{grouped}{frac} {}", self.symbol, self.code)
            .trim_end()
            .to_string()
    }
}

/// Tarifas de un recurso como en Arena: por hora ocupado, por hora ocioso y por uso.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResourceRate {
    /// Equipo o paso «Proceso» de una secuencia.
    pub resource_id: ElementId,
    pub busy_per_h: Rate,
    pub idle_per_h: Rate,
    pub per_use: Rate,
}

/// Operadores de un turno o rol.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Labor {
    pub role: String,
    pub operators: Rate,
    pub per_hour: Rate,
    /// Prestaciones e impuestos sobre el salario, en %.
    pub surcharge_pct: Rate,
}

/// Periodo de la tarifa de energía según la hora del día.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Period {
    Base,
    Mid,
    Peak,
}

impl Period {
    pub const ALL: [Self; 3] = [Self::Base, Self::Mid, Self::Peak];

    pub fn label(self) -> &'static str {
        match self {
            Self::Base => "Base",
            Self::Mid => "Intermedia",
            Self::Peak => "Punta",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Energy {
    /// Tarifa única por kWh; con horario, la de base.
    pub per_kwh: Rate,
    /// Tarifa por periodo (punta, intermedia y base).
    pub by_period: bool,
    pub mid_per_kwh: Rate,
    pub peak_per_kwh: Rate,
    /// Horas del día [desde, hasta) de cada periodo; lo demás es base.
    pub mid_hours: Vec<(u8, u8)>,
    pub peak_hours: Vec<(u8, u8)>,
    /// Hora del día en que empieza la simulación.
    pub start_hour: f64,
    /// Cargo por demanda máxima, por kW al mes.
    pub demand_per_kw: Rate,
}

impl Default for Energy {
    fn default() -> Self {
        Self {
            per_kwh: Rate::default(),
            by_period: false,
            mid_per_kwh: Rate::default(),
            peak_per_kwh: Rate::default(),
            mid_hours: vec![(6, 18), (22, 24)],
            peak_hours: vec![(18, 22)],
            start_hour: 8.0,
            demand_per_kw: Rate::default(),
        }
    }
}

impl Energy {
    /// El periodo a `sim_s` segundos del inicio.
    pub fn period_at(&self, sim_s: f64) -> Period {
        if !self.by_period {
            return Period::Base;
        }
        let hour = (self.start_hour + sim_s / 3600.0).rem_euclid(24.0);
        let inside = |list: &[(u8, u8)]| {
            list.iter()
                .any(|(a, b)| hour >= f64::from(*a) && hour < f64::from(*b))
        };
        if inside(&self.peak_hours) {
            Period::Peak
        } else if inside(&self.mid_hours) {
            Period::Mid
        } else {
            Period::Base
        }
    }

    pub fn rate(&self, p: Period) -> &Rate {
        match p {
            Period::Base => &self.per_kwh,
            Period::Mid => &self.mid_per_kwh,
            Period::Peak => &self.peak_per_kwh,
        }
    }
}

/// Agua u otro servicio: cantidad por lote y por hora de operación, con su precio.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Service {
    pub name: String,
    /// «L», «m³», «kg»…
    pub unit: String,
    pub price: Rate,
    pub per_batch: Rate,
    pub per_hour: Rate,
}

/// Duración de un periodo para prorratear un costo fijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Every {
    Hour,
    Day,
    #[default]
    Month,
    Year,
}

impl Every {
    pub const ALL: [Self; 4] = [Self::Hour, Self::Day, Self::Month, Self::Year];

    pub fn hours(self) -> f64 {
        match self {
            Self::Hour => 1.0,
            Self::Day => 24.0,
            Self::Month => 730.0,
            Self::Year => 8760.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Hour => "por hora",
            Self::Day => "por día",
            Self::Month => "por mes",
            Self::Year => "por año",
        }
    }
}

/// Renta, depreciación u otro costo fijo, prorrateado por el tiempo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Overhead {
    pub name: String,
    pub amount: Rate,
    pub every: Every,
}

/// Costo estándar de un material, cuando el lote no trae precio.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StandardCost {
    pub material_id: ElementId,
    pub per_unit: Rate,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CostSettings {
    pub currency: Currency,
    /// Tarifas para el recurso que no tiene las suyas.
    pub default_resource: ResourceRate,
    pub resources: Vec<ResourceRate>,
    pub labor: Vec<Labor>,
    pub energy: Energy,
    pub services: Vec<Service>,
    pub overheads: Vec<Overhead>,
    pub materials: Vec<StandardCost>,
    /// Merma sobre el costo de los materiales, en %.
    pub scrap_pct: Rate,
    /// Costo por hora de una entidad esperando en cola (Arena).
    pub wait_per_h: Rate,
    /// Costo por hora de una entidad en el sistema, para dar dinero a VA y NVA.
    pub entity_per_h: Rate,
    /// Hora de técnico en reparaciones y mantenimiento, y refacciones por falla (ADR 0012).
    pub technician_per_h: Rate,
    pub per_failure: Rate,
    /// Aviso visible, por ejemplo «valores de ejemplo, no verificados».
    pub note: String,
}

impl CostSettings {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn resource(&self, id: &ElementId) -> &ResourceRate {
        self.resources
            .iter()
            .find(|r| &r.resource_id == id)
            .unwrap_or(&self.default_resource)
    }

    pub fn standard(&self, material_id: &ElementId) -> Option<&Rate> {
        self.materials
            .iter()
            .find(|m| &m.material_id == material_id)
            .map(|m| &m.per_unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_like_es_mx() {
        let c = Currency::default();
        assert_eq!(c.format(1234.5), "$1,234.50 MXN");
        assert_eq!(c.format(-0.001), "$0.00 MXN");
        assert_eq!(c.format(-1_000_000.0), "-$1,000,000.00 MXN");
    }

    #[test]
    fn periods_by_hour() {
        let e = Energy {
            by_period: true,
            ..Energy::default()
        };
        // Empieza a las 8: intermedia; 10 h después son las 18: punta; a las 2: base.
        assert_eq!(e.period_at(0.0), Period::Mid);
        assert_eq!(e.period_at(10.0 * 3600.0), Period::Peak);
        assert_eq!(e.period_at(18.0 * 3600.0), Period::Base);
        assert_eq!(Energy::default().period_at(10.0 * 3600.0), Period::Base);
    }
}
