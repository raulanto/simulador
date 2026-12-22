//! Agregados por intervalo (minuto u hora): mínimo, máximo, promedio y último de cada tag,
//! calculados al vuelo con cada lectura (sin reducir) y cerrados al pasar al siguiente.

use std::collections::BTreeMap;

pub const MINUTE_S: f64 = 60.0;
pub const HOUR_S: f64 = 3600.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bucket {
    /// Inicio del intervalo en s simulados.
    pub start_s: f64,
    pub min: f64,
    pub max: f64,
    pub sum: f64,
    pub n: u32,
    pub last: f64,
}

impl Bucket {
    pub fn mean(&self) -> f64 {
        if self.n == 0 {
            0.0
        } else {
            self.sum / f64::from(self.n)
        }
    }
}

#[derive(Debug, Clone)]
pub struct Aggregator {
    width_s: f64,
    open: BTreeMap<String, Bucket>,
}

impl Aggregator {
    pub fn new(width_s: f64) -> Self {
        Self {
            width_s: width_s.max(1.0),
            open: BTreeMap::new(),
        }
    }

    /// Suma la lectura; devuelve el intervalo de ese tag que se cerró, si alguno.
    pub fn push(&mut self, tag: &str, t_s: f64, v: f64) -> Option<(String, Bucket)> {
        if !v.is_finite() {
            return None;
        }
        let start_s = (t_s / self.width_s).floor() * self.width_s;
        let fresh = Bucket {
            start_s,
            min: v,
            max: v,
            sum: v,
            n: 1,
            last: v,
        };
        match self.open.get_mut(tag) {
            Some(b) if b.start_s == start_s => {
                b.min = b.min.min(v);
                b.max = b.max.max(v);
                b.sum += v;
                b.n += 1;
                b.last = v;
                None
            }
            Some(b) => {
                let closed = std::mem::replace(b, fresh);
                Some((tag.to_string(), closed))
            }
            None => {
                self.open.insert(tag.to_string(), fresh);
                None
            }
        }
    }

    /// Cierra todo lo abierto (fin de la corrida).
    pub fn flush(&mut self) -> Vec<(String, Bucket)> {
        std::mem::take(&mut self.open).into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_a_minute_with_min_max_mean_and_last() {
        let mut a = Aggregator::new(MINUTE_S);
        for (t, v) in [(0.0, 2.0), (30.0, 4.0), (59.0, 3.0)] {
            assert!(a.push("TT", t, v).is_none());
        }
        let Some((tag, b)) = a.push("TT", 60.0, 9.0) else {
            panic!("debió cerrar el minuto")
        };
        assert_eq!(
            (tag.as_str(), b.min, b.max, b.mean(), b.last, b.n),
            ("TT", 2.0, 4.0, 3.0, 3.0, 3)
        );
        assert_eq!(a.flush()[0].1.start_s, 60.0);
    }
}
