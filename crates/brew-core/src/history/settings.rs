//! Configuración del historial por proyecto (esquema 20): reducción de datos y retención.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistorySettings {
    /// Guardar las corridas de la simulación interactiva.
    pub record: bool,
    /// Banda muerta por defecto en % del rango del sensor (si no, su resolución).
    pub band_pct: f64,
    /// Se guarda una lectura al menos cada tanto aunque no cambie (latido), en s simulados.
    pub heartbeat_s: f64,
    /// Días que se guarda el detalle; 0 = sin límite.
    pub detail_days: u32,
    /// Días de los agregados por minuto; 0 = sin límite.
    pub minute_days: u32,
    /// Días de los agregados por hora; 0 = sin límite (por defecto).
    pub hour_days: u32,
    /// Eventos de la bitácora que se quedan en memoria (esquema 26); los anteriores se guardan
    /// en la base y se leen de ahí. 0 = todos en memoria. Sin base no se olvida nada.
    pub log_window: u32,
}

impl Default for HistorySettings {
    fn default() -> Self {
        Self {
            record: true,
            band_pct: 0.5,
            heartbeat_s: 60.0,
            detail_days: 30,
            minute_days: 365,
            hour_days: 0,
            log_window: 5_000,
        }
    }
}

impl HistorySettings {
    /// Problemas por campo, para la configuración.
    pub fn problems(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if !(0.0..=50.0).contains(&self.band_pct) || !self.band_pct.is_finite() {
            out.push(("banda", "la banda va de 0 a 50 % del rango".into()));
        }
        if !(self.heartbeat_s >= 1.0 && self.heartbeat_s <= 86_400.0) {
            out.push(("latido", "el latido va de 1 s a un día".into()));
        }
        let short = |d: u32, longer: u32| d != 0 && (longer == 0 || d <= longer);
        if self.detail_days != 0 && !short(self.detail_days, self.minute_days) {
            out.push((
                "detalle",
                "el detalle no puede durar más que los agregados por minuto".into(),
            ));
        }
        if self.log_window != 0 && self.log_window < MIN_LOG_WINDOW {
            out.push((
                "ventana",
                format!(
                    "la bitácora en memoria guarda al menos {MIN_LOG_WINDOW} eventos (0 = todos)"
                ),
            ));
        }
        out
    }
}

/// La ventana más chica de la bitácora en memoria.
pub const MIN_LOG_WINDOW: u32 = 100;
