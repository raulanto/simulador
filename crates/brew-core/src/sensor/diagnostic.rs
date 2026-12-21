//! Diagnóstico del instrumento según NAMUR NE 107 y señal 4–20 mA con los niveles de NAMUR
//! NE 43. Las fallas se simulan (modo prueba): el motor deforma la lectura y aquí se deduce la
//! corriente, el estado NE 107 y si la lectura es confiable.
//!
//! NE 43: 3,8–20,5 mA es medición (con saturación en los extremos); ≤ 3,6 mA o ≥ 21 mA es
//! falla del lazo.

use serde::{Deserialize, Serialize};

use crate::event::Severity;
use crate::units::Range;

/// Corriente de un lazo abierto (no circula) y de un cortocircuito, en mA.
pub const OPEN_LOOP_MA: f64 = 0.0;
pub const SHORT_CIRCUIT_MA: f64 = 22.0;
/// Saturación de NE 43 por debajo de 4 mA y por encima de 20 mA.
pub const SATURATION_LOW_MA: f64 = 3.8;
pub const SATURATION_HIGH_MA: f64 = 20.5;
/// Límites de falla de NE 43.
pub const FAIL_LOW_MA: f64 = 3.6;
pub const FAIL_HIGH_MA: f64 = 21.0;

/// Falla que se simula en un sensor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SensorFault {
    OpenLoop,
    ShortCircuit,
    OverRange,
    UnderRange,
    /// La lectura se aleja poco a poco del valor real.
    Drift,
    /// La lectura se queda fija.
    Frozen,
    /// Ruido diez veces mayor que el del instrumento.
    ExcessNoise,
    /// Picos aislados (outliers) con la probabilidad y el tamaño de `SensorSim`.
    Spikes,
    /// Sin comunicación: no llegan lecturas (la última queda vieja).
    CommLoss,
    /// Batería baja de un transmisor inalámbrico: se pierde una de cada cuatro lecturas.
    LowBattery,
}

impl SensorFault {
    pub const ALL: [Self; 10] = [
        Self::OpenLoop,
        Self::ShortCircuit,
        Self::OverRange,
        Self::UnderRange,
        Self::Drift,
        Self::Frozen,
        Self::ExcessNoise,
        Self::Spikes,
        Self::CommLoss,
        Self::LowBattery,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenLoop => "Lazo abierto",
            Self::ShortCircuit => "Cortocircuito",
            Self::OverRange => "Sobrerango",
            Self::UnderRange => "Bajo rango",
            Self::Drift => "Deriva",
            Self::Frozen => "Valor congelado",
            Self::ExcessNoise => "Ruido excesivo",
            Self::Spikes => "Picos",
            Self::CommLoss => "Pérdida de comunicación",
            Self::LowBattery => "Batería baja",
        }
    }
}

/// Estado del instrumento según NAMUR NE 107.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Ne107 {
    #[default]
    Ok,
    /// F: falla, la salida no vale.
    Failure,
    /// C: verificación de función, la salida no vale por un rato.
    FunctionCheck,
    /// S: fuera de especificación, la salida es dudosa.
    OutOfSpecification,
    /// M: requiere mantenimiento, la salida todavía vale.
    MaintenanceRequired,
}

impl Ne107 {
    pub fn code(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Failure => "F",
            Self::FunctionCheck => "C",
            Self::OutOfSpecification => "S",
            Self::MaintenanceRequired => "M",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ok => "Sin diagnóstico",
            Self::Failure => "Falla",
            Self::FunctionCheck => "Verificación de función",
            Self::OutOfSpecification => "Fuera de especificación",
            Self::MaintenanceRequired => "Requiere mantenimiento",
        }
    }

    /// Qué significa para quien opera (NE 107).
    pub fn meaning(self) -> &'static str {
        match self {
            Self::Ok => "el instrumento no reporta problemas",
            Self::Failure => "la salida no vale: se trata como lectura perdida",
            Self::FunctionCheck => "la salida no vale por un rato (prueba, ajuste o simulación)",
            Self::OutOfSpecification => "la salida es dudosa: fuera de rango o de condiciones",
            Self::MaintenanceRequired => "la salida todavía vale, pero pide mantenimiento",
        }
    }

    /// La lectura sirve para interbloqueos, etapas y secuencias. F y C no.
    pub fn reliable(self) -> bool {
        !matches!(self, Self::Failure | Self::FunctionCheck)
    }

    /// Severidad de la alerta de diagnóstico.
    pub fn severity(self) -> Severity {
        match self {
            Self::Failure => Severity::Critical,
            Self::OutOfSpecification | Self::FunctionCheck => Severity::Warning,
            Self::Ok | Self::MaintenanceRequired => Severity::Info,
        }
    }
}

/// Lo que se sabe del instrumento después de una lectura.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Diagnosis {
    pub status: Ne107,
    /// Corriente del lazo, si la señal es 4–20 mA.
    pub ma: Option<f64>,
    pub fault: Option<SensorFault>,
}

/// Corriente proporcional en 4–20 mA, saturada como pide NE 43 (3,8–20,5 mA).
pub fn signal_ma(value: f64, range: Range) -> f64 {
    let span = range.max - range.min;
    if span <= 0.0 || !value.is_finite() {
        return OPEN_LOOP_MA;
    }
    (4.0 + 16.0 * (value - range.min) / span).clamp(SATURATION_LOW_MA, SATURATION_HIGH_MA)
}

/// Estado NE 107 y corriente de un sensor con su lectura, su falla simulada (si hay) y su
/// rango LRV–URV. `current`: la señal es 4–20 mA.
pub fn diagnose(value: f64, range: Range, fault: Option<SensorFault>, current: bool) -> Diagnosis {
    use SensorFault::*;
    let (status, ma) = match fault {
        Some(OpenLoop) => (Ne107::Failure, OPEN_LOOP_MA),
        Some(ShortCircuit) => (Ne107::Failure, SHORT_CIRCUIT_MA),
        Some(OverRange) => (Ne107::OutOfSpecification, SATURATION_HIGH_MA),
        Some(UnderRange) => (Ne107::OutOfSpecification, SATURATION_LOW_MA),
        // El autodiagnóstico detecta el sensor que no responde.
        Some(Frozen) => (Ne107::Failure, signal_ma(value, range)),
        Some(ExcessNoise) => (Ne107::OutOfSpecification, signal_ma(value, range)),
        Some(Drift) => (Ne107::MaintenanceRequired, signal_ma(value, range)),
        Some(Spikes) => (Ne107::OutOfSpecification, signal_ma(value, range)),
        // El receptor no sabe nada del valor: la última lectura no vale.
        Some(CommLoss) => (Ne107::Failure, signal_ma(value, range)),
        Some(LowBattery) => (Ne107::MaintenanceRequired, signal_ma(value, range)),
        None => {
            let ma = signal_ma(value, range);
            let saturated = value > range.max || value < range.min;
            let status = if !(FAIL_LOW_MA..FAIL_HIGH_MA).contains(&ma) {
                Ne107::Failure
            } else if saturated {
                Ne107::OutOfSpecification
            } else {
                Ne107::Ok
            };
            (status, ma)
        }
    };
    Diagnosis {
        status,
        ma: current.then_some(ma),
        fault,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: Range = Range {
        min: 0.0,
        max: 100.0,
    };

    #[test]
    fn current_follows_ne_43() {
        assert_eq!(signal_ma(0.0, R), 4.0);
        assert_eq!(signal_ma(50.0, R), 12.0);
        assert_eq!(signal_ma(100.0, R), 20.0);
        assert_eq!(signal_ma(150.0, R), SATURATION_HIGH_MA);
        assert_eq!(signal_ma(-20.0, R), SATURATION_LOW_MA);
    }

    #[test]
    fn every_fault_has_its_current_and_ne_107_state() {
        let d = |f| diagnose(40.0, R, Some(f), true);
        assert_eq!(d(SensorFault::OpenLoop).ma, Some(0.0));
        assert!(
            d(SensorFault::OpenLoop)
                .ma
                .is_some_and(|ma| ma <= FAIL_LOW_MA)
        );
        assert!(
            d(SensorFault::ShortCircuit)
                .ma
                .is_some_and(|ma| ma >= FAIL_HIGH_MA)
        );
        assert_eq!(d(SensorFault::OverRange).status, Ne107::OutOfSpecification);
        assert_eq!(d(SensorFault::Drift).status, Ne107::MaintenanceRequired);
        assert!(!d(SensorFault::Frozen).status.reliable());
        assert!(d(SensorFault::ExcessNoise).status.reliable());
        assert!(!d(SensorFault::CommLoss).status.reliable());
        assert!(d(SensorFault::Spikes).status.reliable());
        assert_eq!(
            d(SensorFault::LowBattery).status,
            Ne107::MaintenanceRequired
        );
        assert_eq!(diagnose(40.0, R, None, true).status, Ne107::Ok);
        assert_eq!(diagnose(40.0, R, None, false).ma, None);
        assert_eq!(
            diagnose(130.0, R, None, true).status,
            Ne107::OutOfSpecification
        );
    }
}
