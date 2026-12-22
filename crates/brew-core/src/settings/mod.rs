//! Configuración del proyecto (esquema 8): datos generales, simulación, plano, almacén y lotes,
//! y alertas. Lo que el código ya usa: semilla y paso de la simulación, y cuadrícula del plano.
//! Lo demás se guarda desde ya y lo consume la segunda ronda (varios almacenes, reglas de lote).

mod check;
mod lot;
mod units;

use serde::{Deserialize, Serialize};

pub use check::Problem;
pub use lot::{LOT_TOKENS, supplier_lot_problem};
pub use units::Units;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub code: String,
    pub description: String,
    /// Tipo de industria o proceso: «Cervecería», «Tratamiento de agua»…
    pub industry: String,
    pub owner: String,
    pub location: String,
    /// Zona horaria IANA, por ejemplo `America/Mexico_City`.
    pub timezone: String,
    /// Etiqueta de idioma de la interfaz, por ejemplo `es-ES`.
    pub language: String,
    /// Decimales al mostrar lecturas.
    pub decimals: u8,
    /// Formato de fecha al mostrar, por ejemplo `AAAA-MM-DD`.
    pub date_format: String,
}

impl Default for General {
    fn default() -> Self {
        Self {
            code: String::new(),
            description: String::new(),
            industry: String::new(),
            owner: String::new(),
            location: String::new(),
            timezone: "America/Mexico_City".into(),
            language: "es-ES".into(),
            decimals: 1,
            date_format: "AAAA-MM-DD".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Simulation {
    /// Paso fijo del motor en s.
    pub dt_s: f64,
    pub seed: u64,
    /// Velocidad al abrir: 1, 10, 60 o 600 veces el tiempo real.
    pub speed: u32,
    /// Temperatura ambiente en °C.
    pub ambient_c: f64,
}

impl Default for Simulation {
    fn default() -> Self {
        Self {
            dt_s: 1.0,
            seed: 42,
            speed: 1,
            ambient_c: 18.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    /// Área de trabajo del plano en mm.
    pub width_mm: f64,
    pub height_mm: f64,
    /// Paso de la cuadrícula de ajuste en mm.
    pub grid_mm: f64,
    pub snap: bool,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            width_mm: 8000.0,
            height_mm: 4000.0,
            grid_mm: 50.0,
            snap: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PickPolicy {
    /// Primero lo que caduca primero.
    #[default]
    Fefo,
    /// Primero lo que entró primero.
    Fifo,
}

impl PickPolicy {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fefo => "FEFO (primero lo que caduca)",
            Self::Fifo => "FIFO (primero lo que entró)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    /// Nombre del almacén principal.
    pub warehouse: String,
    /// Prefijo del lote interno, por ejemplo `L`.
    pub lot_prefix: String,
    /// Formato del lote interno: `{prefijo}`, `{n}` (contador), `{fecha}`, `{aammdd}`,
    /// `{material}` y `{almacen}` (`lot.rs`).
    pub lot_format: String,
    /// Días antes de la caducidad en que se avisa.
    pub expiry_alert_days: u32,
    pub policy: PickPolicy,
    /// Todo lote nuevo entra en cuarentena hasta inspeccionarlo.
    pub inspection_required: bool,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            warehouse: "Almacén principal".into(),
            lot_prefix: "L".into(),
            lot_format: "{prefijo}-{n}".into(),
            expiry_alert_days: 30,
            policy: PickPolicy::Fefo,
            inspection_required: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    /// Retardo por defecto antes de levantar una alerta, en s.
    pub delay_s: f64,
    /// Histéresis por defecto, en la unidad del sensor.
    pub hysteresis: f64,
}

impl Default for Alerts {
    fn default() -> Self {
        Self {
            delay_s: 5.0,
            hysteresis: 0.5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    pub general: General,
    pub simulation: Simulation,
    pub plan: Plan,
    pub store: Store,
    pub alerts: Alerts,
    /// Unidades de visualización (esquema 10).
    pub units: Units,
    /// Historial: reducción de datos y retención (esquema 20, ADR 0009).
    pub history: crate::history::HistorySettings,
}

impl Settings {
    /// Cuadrícula de ajuste del plano: sin ajuste, paso 0.
    pub fn grid(&self) -> crate::layout::Grid {
        crate::layout::Grid {
            step_mm: if self.plan.snap {
                self.plan.grid_mm
            } else {
                0.0
            },
        }
    }
}
