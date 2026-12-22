//! Distribuciones de vida y reparación (MTBF y MTTR), en horas o en ciclos según la base de la
//! falla. Se muestrean con el mismo `Rng` sembrado de las secuencias, así una corrida con la
//! misma semilla falla igual.

use serde::{Deserialize, Serialize};

use crate::sequence::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Life {
    Fixed(f64),
    Exponential {
        mean: f64,
    },
    /// Forma k (k < 1 mortalidad infantil, k = 1 exponencial, k > 1 desgaste) y escala η.
    Weibull {
        shape: f64,
        scale: f64,
    },
    Triangular {
        min: f64,
        mode: f64,
        max: f64,
    },
}

impl Default for Life {
    fn default() -> Self {
        Self::Exponential { mean: 100.0 }
    }
}

impl Life {
    pub const KINDS: [(&'static str, &'static str); 4] = [
        ("fija", "Fija"),
        ("exponencial", "Exponencial"),
        ("weibull", "Weibull"),
        ("triangular", "Triangular"),
    ];

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Fixed(_) => "fija",
            Self::Exponential { .. } => "exponencial",
            Self::Weibull { .. } => "weibull",
            Self::Triangular { .. } => "triangular",
        }
    }

    /// Otra forma con la misma media, para cambiar de distribución sin perder el valor.
    pub fn with_kind(&self, kind: &str) -> Self {
        let m = self.mean();
        match kind {
            "fija" => Self::Fixed(m),
            "weibull" => Self::Weibull {
                shape: 1.5,
                scale: m / gamma(1.0 + 1.0 / 1.5),
            },
            "triangular" => Self::Triangular {
                min: m * 0.5,
                mode: m,
                max: m * 1.5,
            },
            _ => Self::Exponential { mean: m },
        }
    }

    pub fn label(&self, unit: &str) -> String {
        match *self {
            Self::Fixed(v) => format!("fija {v} {unit}"),
            Self::Exponential { mean } => format!("exponencial, media {mean} {unit}"),
            Self::Weibull { shape, scale } => format!("Weibull k = {shape}, η = {scale} {unit}"),
            Self::Triangular { min, mode, max } => format!("triangular {min}–{mode}–{max} {unit}"),
        }
    }

    pub fn mean(&self) -> f64 {
        match *self {
            Self::Fixed(v) => v,
            Self::Exponential { mean } => mean,
            Self::Weibull { shape, scale } => scale * gamma(1.0 + 1.0 / shape),
            Self::Triangular { min, mode, max } => (min + mode + max) / 3.0,
        }
    }

    pub fn problem(&self) -> Option<&'static str> {
        let pos = |v: f64| v.is_finite() && v > 0.0;
        let ok = match *self {
            Self::Fixed(v) => pos(v),
            Self::Exponential { mean } => pos(mean),
            Self::Weibull { shape, scale } => pos(shape) && pos(scale),
            Self::Triangular { min, mode, max } => {
                min.is_finite() && min >= 0.0 && min <= mode && mode <= max && pos(max)
            }
        };
        (!ok).then_some("los valores deben ser positivos (y mín ≤ moda ≤ máx)")
    }

    /// Una muestra, nunca negativa.
    pub fn sample(&self, rng: &mut Rng) -> f64 {
        let u = 1.0 - rng.unit();
        let v = match *self {
            Self::Fixed(v) => v,
            Self::Exponential { mean } => -mean * u.max(1e-12).ln(),
            Self::Weibull { shape, scale } => scale * (-u.max(1e-12).ln()).powf(1.0 / shape),
            Self::Triangular { min, mode, max } => {
                let span = max - min;
                if span <= 0.0 {
                    min
                } else {
                    let c = (mode - min) / span;
                    let u = 1.0 - u;
                    if u < c {
                        min + (u * span * (mode - min)).sqrt()
                    } else {
                        max - ((1.0 - u) * span * (max - mode)).sqrt()
                    }
                }
            }
        };
        v.max(0.0)
    }
}

/// Γ(x) por la aproximación de Lanczos (g = 7), suficiente para la media de Weibull.
pub fn gamma(x: f64) -> f64 {
    const C: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return std::f64::consts::PI / ((std::f64::consts::PI * x).sin() * gamma(1.0 - x));
    }
    let x = x - 1.0;
    let t = x + 7.5;
    let a = C[1..]
        .iter()
        .enumerate()
        .fold(C[0], |a, (i, c)| a + c / (x + i as f64 + 1.0));
    (2.0 * std::f64::consts::PI).sqrt() * t.powf(x + 0.5) * (-t).exp() * a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamma_and_means() {
        assert!((gamma(5.0) - 24.0).abs() < 1e-9);
        assert!((gamma(0.5) - std::f64::consts::PI.sqrt()).abs() < 1e-9);
        let w = Life::Weibull {
            shape: 1.0,
            scale: 10.0,
        };
        assert!((w.mean() - 10.0).abs() < 1e-9);
        assert!((Life::Fixed(3.0).with_kind("weibull").mean() - 3.0).abs() < 1e-9);
    }

    #[test]
    fn samples_average_to_the_mean() {
        let mut rng = Rng(7);
        for life in [
            Life::Exponential { mean: 5.0 },
            Life::Weibull {
                shape: 2.0,
                scale: 5.0,
            },
            Life::Triangular {
                min: 1.0,
                mode: 2.0,
                max: 6.0,
            },
        ] {
            let n = 40_000;
            let m: f64 = (0..n).map(|_| life.sample(&mut rng)).sum::<f64>() / n as f64;
            assert!((m - life.mean()).abs() / life.mean() < 0.03, "{life:?} {m}");
        }
        assert!(Life::Fixed(0.0).problem().is_some());
    }
}
