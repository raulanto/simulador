//! Cómo se simula un sensor además del proceso (modo prueba): perfil de prueba, valor forzado,
//! deriva por uso, picos, red (latencia, jitter, pérdida) y batería de los inalámbricos.
//! En modo real no se usa. Los valores por defecto dejan el sensor leyendo la planta tal cual.

use serde::{Deserialize, Serialize};

use super::SensorKind;

/// Señal de prueba que reemplaza al valor del proceso, en la unidad del SI del sensor. El
/// tiempo `t` es el de simulación, en s.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Profile {
    Constant {
        value: f64,
    },
    /// `from` + `rate` por segundo.
    Ramp {
        from: f64,
        rate_per_s: f64,
    },
    Sine {
        mean: f64,
        amplitude: f64,
        period_s: f64,
    },
    /// `before` hasta `at_s` y `after` desde ahí.
    Step {
        before: f64,
        after: f64,
        at_s: f64,
    },
    /// Ciclo de 24 h de temperatura ambiente: mínimo a las 6:00 y máximo a las 18:00, con el
    /// inicio de la simulación a las 0:00.
    Daily {
        mean: f64,
        amplitude: f64,
    },
}

impl Profile {
    pub fn value(self, t: f64) -> f64 {
        use std::f64::consts::TAU;
        match self {
            Profile::Constant { value } => value,
            Profile::Ramp { from, rate_per_s } => from + rate_per_s * t,
            Profile::Sine {
                mean,
                amplitude,
                period_s,
            } if period_s > 0.0 => mean + amplitude * (TAU * t / period_s).sin(),
            Profile::Sine { mean, .. } => mean,
            Profile::Step {
                before,
                after,
                at_s,
            } => {
                if t < at_s {
                    before
                } else {
                    after
                }
            }
            Profile::Daily { mean, amplitude } => {
                mean - amplitude * (TAU * (t / 3600.0 - 6.0) / 24.0 + TAU / 4.0).sin()
            }
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Profile::Constant { .. } => "Constante",
            Profile::Ramp { .. } => "Rampa",
            Profile::Sine { .. } => "Senoidal",
            Profile::Step { .. } => "Escalón",
            Profile::Daily { .. } => "Ciclo diario",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SensorSim {
    /// Sin perfil, el sensor lee el proceso.
    pub profile: Option<Profile>,
    /// Valor forzado a la salida, sin filtro ni ruido.
    pub forced: Option<f64>,
    /// Deriva por uso, en la unidad del sensor por hora. Calibrar la pone en cero.
    pub drift_per_h: f64,
    /// Con la falla «Picos»: probabilidad por muestra (0–1).
    pub spike_chance: f64,
    /// Tamaño de un pico, en fracción del rango.
    pub spike_size: f64,
    /// Retardo de la red hasta el receptor, en ms.
    pub latency_ms: f64,
    /// Variación del retardo (uniforme ±), en ms.
    pub jitter_ms: f64,
    /// Fracción de muestras que la red pierde (0–1).
    pub loss: f64,
}

impl Default for SensorSim {
    fn default() -> Self {
        SensorSim {
            profile: None,
            forced: None,
            drift_per_h: 0.0,
            spike_chance: 0.05,
            spike_size: 0.25,
            latency_ms: 0.0,
            jitter_ms: 0.0,
            loss: 0.0,
        }
    }
}

impl SensorSim {
    pub fn is_default(&self) -> bool {
        *self == SensorSim::default()
    }

    /// Si la entrega pasa por la red simulada (y no llega en el mismo paso).
    pub fn networked(&self) -> bool {
        self.latency_ms > 0.0 || self.jitter_ms > 0.0 || self.loss > 0.0
    }

    /// Qué está mal, para el formulario y la consola.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let finite = [
            self.drift_per_h,
            self.spike_chance,
            self.spike_size,
            self.latency_ms,
            self.jitter_ms,
            self.loss,
        ]
        .iter()
        .chain(self.forced.iter())
        .all(|v| v.is_finite());
        if !finite {
            out.push("los valores de simulación deben ser números".into());
        }
        if !(0.0..=1.0).contains(&self.spike_chance) || !(0.0..=1.0).contains(&self.loss) {
            out.push("la probabilidad de pico y la pérdida van de 0 a 1".into());
        }
        if self.latency_ms < 0.0 || self.jitter_ms < 0.0 || self.spike_size < 0.0 {
            out.push("latencia, jitter y tamaño de pico no pueden ser negativos".into());
        }
        if let Some(Profile::Sine { period_s, .. }) = self.profile
            && period_s <= 0.0
        {
            out.push("el periodo de la senoidal debe ser mayor que cero".into());
        }
        out
    }
}

/// Periodo de muestreo típico de una variable, en s (una lectura cada tanto).
pub fn default_period_s(kind: SensorKind) -> f64 {
    match kind {
        SensorKind::Flow | SensorKind::Pressure => 0.5,
        SensorKind::Temperature | SensorKind::Level | SensorKind::Density => 1.0,
        SensorKind::Ph | SensorKind::Conductivity | SensorKind::DissolvedOxygen => 5.0,
        SensorKind::Co2 | SensorKind::Turbidity => 10.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_follow_their_shape() {
        let sine = Profile::Sine {
            mean: 20.0,
            amplitude: 5.0,
            period_s: 100.0,
        };
        assert!((sine.value(25.0) - 25.0).abs() < 1e-9);
        let ramp = Profile::Ramp {
            from: 10.0,
            rate_per_s: 0.5,
        };
        assert_eq!(ramp.value(10.0), 15.0);
        let step = Profile::Step {
            before: 1.0,
            after: 2.0,
            at_s: 5.0,
        };
        assert_eq!((step.value(4.9), step.value(5.0)), (1.0, 2.0));
        let day = Profile::Daily {
            mean: 20.0,
            amplitude: 6.0,
        };
        assert!(
            (day.value(6.0 * 3600.0) - 14.0).abs() < 1e-9,
            "mínimo a las 6"
        );
        assert!(
            (day.value(18.0 * 3600.0) - 26.0).abs() < 1e-9,
            "máximo a las 18"
        );
    }

    #[test]
    fn default_reads_the_plant_and_bad_values_are_named() {
        let s = SensorSim::default();
        assert!(s.is_default() && !s.networked() && s.problems().is_empty());
        let bad = SensorSim {
            loss: 2.0,
            latency_ms: -1.0,
            ..SensorSim::default()
        };
        assert_eq!(bad.problems().len(), 2);
    }
}
