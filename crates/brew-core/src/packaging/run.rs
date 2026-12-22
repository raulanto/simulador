//! Lo que pasa en la línea durante la corrida (no se guarda en el proyecto).

use crate::id::ElementId;
use crate::manufacturing::Cause;
use crate::sequence::Rng;

/// Segundos sin material o sin lugar antes de contarlo como paro (y a todo lo que da antes
/// de darlo por terminado).
pub const MICRO_STOP_S: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineState {
    #[default]
    Idle,
    Running,
    /// Terminó: se registró el producto terminado.
    Done,
}

impl LineState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Detenida",
            Self::Running => "Envasando",
            Self::Done => "Terminada",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct StationRun {
    /// Fracción de la siguiente unidad.
    pub progress: f64,
    /// Lo que hay en el transportador que la sigue.
    pub buffer: u32,
    pub made: u64,
    pub good: u64,
    /// Unidades que entraron (para los insumos).
    pub taken: u64,
    pub setup_left_s: f64,
    /// Segundos seguidos haciendo menos de lo que puede (sin material o sin lugar) y a todo
    /// lo que da: el paro empieza tras `MICRO_STOP_S` de lo primero y termina tras otro tanto
    /// de lo segundo, para no llenar la bitácora con paros de un segundo.
    pub short_s: f64,
    pub free_s: f64,
    pub down: Option<Cause>,
}

#[derive(Debug, Clone, Default)]
pub struct LineRun {
    pub state: LineState,
    pub batch_id: Option<ElementId>,
    pub planned: u64,
    /// Botellas que entraron a la línea.
    pub started: u64,
    pub liters_left: f64,
    pub filled_l: f64,
    /// Litros en botellas rechazadas (llenado bajo o inspección).
    pub scrap_l: f64,
    /// Litros sacados del tanque que aún no se avisan al motor.
    pub undrawn_l: f64,
    /// Botellas buenas al final de la parte de botellas (antes de encajonar).
    pub bottles: u64,
    pub cases: u64,
    pub pallets: u64,
    pub rejected: u64,
    pub from_s: f64,
    pub to_s: Option<f64>,
    pub stations: Vec<StationRun>,
    pub rng: Option<Rng>,
    /// Lote de producto terminado registrado al terminar.
    pub lot_id: Option<ElementId>,
}

impl LineRun {
    pub fn running(&self) -> bool {
        self.state == LineState::Running
    }

    /// OEE de la línea: botellas buenas contra lo que daría el cuello de botella en el tiempo
    /// de la corrida.
    pub fn oee(&self, bottleneck_per_s: f64, now_s: f64) -> f64 {
        let span = self.to_s.unwrap_or(now_s) - self.from_s;
        if span <= 0.0 || bottleneck_per_s <= 0.0 || !bottleneck_per_s.is_finite() {
            return f64::NAN;
        }
        (self.bottles as f64 / (bottleneck_per_s * span)).min(1.0)
    }
}
