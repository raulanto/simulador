//! Diferencia entre dos escenarios (B − A) con su IC 95 % de Welch: dice si la diferencia
//! se distingue del ruido de las réplicas.

use crate::experiment::{Summary, t_975};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Difference {
    pub mean: f64,
    /// Semiancho del IC 95 %; infinito si algún lado tiene menos de dos réplicas.
    pub half_width: f64,
}

impl Difference {
    pub fn of(a: &[f64], b: &[f64]) -> Option<Self> {
        let (sa, sb) = (Summary::of(a), Summary::of(b));
        if sa.n == 0 || sb.n == 0 {
            return None;
        }
        let mean = sb.mean - sa.mean;
        if sa.n < 2 || sb.n < 2 {
            return Some(Self {
                mean,
                half_width: f64::INFINITY,
            });
        }
        let (va, vb) = (sa.sd.powi(2) / sa.n as f64, sb.sd.powi(2) / sb.n as f64);
        let se = (va + vb).sqrt();
        // Grados de libertad de Welch–Satterthwaite.
        let df = if se > 0.0 {
            (va + vb).powi(2) / (va.powi(2) / (sa.n - 1) as f64 + vb.powi(2) / (sb.n - 1) as f64)
        } else {
            (sa.n + sb.n - 2) as f64
        };
        Some(Self {
            mean,
            half_width: t_975(df.floor().max(1.0) as usize) * se,
        })
    }

    /// El IC no incluye el cero.
    pub fn significant(&self) -> bool {
        self.half_width.is_finite() && self.mean.abs() > self.half_width
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clear_shift_is_significant_and_noise_is_not() {
        let a = [10.0, 11.0, 9.0, 10.5, 9.5];
        let far: Vec<f64> = a.iter().map(|x| x + 5.0).collect();
        let near: Vec<f64> = a.iter().map(|x| x + 0.1).collect();
        let d = Difference::of(&a, &far).map(|d| (d.mean, d.significant()));
        assert_eq!(d.map(|d| d.1), Some(true));
        assert!((d.map_or(0.0, |d| d.0) - 5.0).abs() < 1e-9);
        assert_eq!(
            Difference::of(&a, &near).map(|d| d.significant()),
            Some(false)
        );
        assert!(Difference::of(&[], &a).is_none());
    }
}
