//! Resumen de una variable sobre las réplicas: n, media, desviación muestral, mínimo, máximo
//! e intervalo de confianza del 95 % con la t de Student (n − 1 grados de libertad).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub n: usize,
    pub mean: f64,
    pub sd: f64,
    pub min: f64,
    pub max: f64,
    /// Semiancho del IC 95 %: la media verdadera está en media ± esto. 0 con n < 2.
    pub half_width: f64,
}

/// t de Student de dos colas al 95 % para `df` grados de libertad.
pub fn t_975(df: usize) -> f64 {
    const T: [f64; 30] = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160,
        2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056,
        2.052, 2.048, 2.045, 2.042,
    ];
    match df {
        0 => f64::INFINITY,
        1..=30 => T[df - 1],
        31..=40 => 2.021,
        41..=60 => 2.000,
        61..=120 => 1.980,
        _ => 1.960,
    }
}

impl Summary {
    pub fn of(values: &[f64]) -> Self {
        let n = values.len();
        if n == 0 {
            return Self::default();
        }
        let mean = values.iter().sum::<f64>() / n as f64;
        let sd = if n > 1 {
            (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
        } else {
            0.0
        };
        let half_width = if n > 1 {
            t_975(n - 1) * sd / (n as f64).sqrt()
        } else {
            0.0
        };
        Self {
            n,
            mean,
            sd,
            min: values.iter().copied().fold(f64::INFINITY, f64::min),
            max: values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            half_width,
        }
    }

    /// El intervalo es ancho frente a la media (más del 10 %): conviene correr más réplicas.
    pub fn wide(&self) -> bool {
        self.n < 2 || self.half_width > 0.1 * self.mean.abs().max(f64::EPSILON)
    }

    /// Réplicas que harían falta para bajar el semiancho a `target` (aprox. n·(h/target)²).
    pub fn replicas_for(&self, target: f64) -> Option<usize> {
        (self.n >= 2 && target > 0.0)
            .then(|| ((self.n as f64) * (self.half_width / target).powi(2)).ceil() as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_data_give_the_textbook_interval() {
        // 2, 4, 4, 4, 5, 5, 7, 9: media 5, desviación muestral 2,138, t(7) = 2,365.
        let s = Summary::of(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]);
        assert_eq!(s.n, 8);
        assert!((s.mean - 5.0).abs() < 1e-12);
        assert!((s.sd - 2.138_089_935).abs() < 1e-6);
        assert!((s.half_width - 2.365 * 2.138_089_935 / 8f64.sqrt()).abs() < 1e-6);
        assert_eq!((s.min, s.max), (2.0, 9.0));
        assert!(s.wide(), "±1,79 sobre 5 es más del 10 %");
        assert_eq!(s.replicas_for(0.5), Some(103));
    }

    #[test]
    fn one_or_no_value_has_no_interval() {
        assert_eq!(Summary::of(&[]).n, 0);
        let one = Summary::of(&[3.0]);
        assert_eq!((one.mean, one.sd, one.half_width), (3.0, 0.0, 0.0));
        assert!(one.wide());
        assert!(t_975(200) < t_975(10));
    }
}
