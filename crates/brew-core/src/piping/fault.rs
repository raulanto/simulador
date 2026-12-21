//! Problemas que se pueden introducir en una línea en modo prueba, programados con inicio y
//! duración en tiempo de simulación.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PipeFault {
    /// Fuga: el porcentaje del caudal que se pierde.
    Leak { pct: f64 },
    /// Obstrucción: el porcentaje del área que queda tapada (100 % la cierra).
    Blockage { pct: f64 },
    /// Ensuciamiento: espesor de la capa, mm (baja el diámetro y sube la rugosidad).
    Fouling { mm: f64 },
    /// Aire atrapado: el caudal baja a la mitad y oscila.
    AirLock,
    /// Ruptura: se pierde todo el caudal.
    Rupture,
    /// Congelamiento: la línea se tapa si el fluido está bajo su punto de congelación.
    Freeze,
    /// Válvula de la línea trabada en una apertura, % (0 la deja cerrada).
    StuckValve { open_pct: f64 },
}

impl PipeFault {
    pub fn label(&self) -> String {
        match self {
            Self::Leak { pct } => format!("Fuga del {pct:.0} % del caudal"),
            Self::Blockage { pct } => format!("Obstrucción del {pct:.0} %"),
            Self::Fouling { mm } => format!("Ensuciamiento de {mm} mm"),
            Self::AirLock => "Aire atrapado".into(),
            Self::Rupture => "Ruptura".into(),
            Self::Freeze => "Congelamiento".into(),
            Self::StuckValve { open_pct } => format!("Válvula trabada al {open_pct:.0} %"),
        }
    }

    pub fn problem(&self) -> Option<&'static str> {
        let pct = |p: f64| !(p.is_finite() && p > 0.0 && p <= 100.0);
        match *self {
            Self::Leak { pct: p } | Self::Blockage { pct: p } if pct(p) => {
                Some("el porcentaje va de 1 a 100")
            }
            Self::StuckValve { open_pct }
                if !(open_pct.is_finite() && (0.0..=100.0).contains(&open_pct)) =>
            {
                Some("la apertura va de 0 a 100 %")
            }
            Self::Fouling { mm } if !(mm.is_finite() && mm > 0.0) => {
                Some("el espesor debe ser mayor que 0")
            }
            _ => None,
        }
    }
}

/// Órdenes de modo prueba sobre una línea.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PipeCommand {
    SetFault {
        connection_id: crate::id::ElementId,
        fault: ScheduledFault,
    },
    ClearFault {
        connection_id: crate::id::ElementId,
    },
}

impl PipeCommand {
    pub fn subject(&self) -> &crate::id::ElementId {
        match self {
            Self::SetFault { connection_id, .. } | Self::ClearFault { connection_id } => {
                connection_id
            }
        }
    }
}

/// Un problema programado: empieza en `start_s` (tiempo de simulación) y dura `duration_s`
/// (`None`: hasta quitarlo).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScheduledFault {
    pub fault: PipeFault,
    pub start_s: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<f64>,
}

impl ScheduledFault {
    pub fn active(&self, now_s: f64) -> bool {
        now_s >= self.start_s && self.duration_s.is_none_or(|d| now_s < self.start_s + d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduled_fault_is_active_inside_its_window() {
        let f = ScheduledFault {
            fault: PipeFault::AirLock,
            start_s: 10.0,
            duration_s: Some(5.0),
        };
        assert!(!f.active(9.0) && f.active(10.0) && f.active(14.9) && !f.active(15.0));
        assert!(PipeFault::Leak { pct: 0.0 }.problem().is_some());
        assert!(PipeFault::Rupture.problem().is_none());
    }
}
