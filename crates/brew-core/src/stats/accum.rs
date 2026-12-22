//! Los acumuladores de Arena: por observación (*tally*, un valor por entidad) y persistentes
//! en el tiempo (ponderados por cuánto duró cada valor). Media y varianza en línea (Welford).

/// Un valor por observación: tiempo en el sistema, espera en cola…
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tally {
    pub n: u64,
    mean: f64,
    m2: f64,
    pub min: f64,
    pub max: f64,
}

impl Tally {
    pub fn add(&mut self, x: f64) {
        if !x.is_finite() {
            return;
        }
        if self.n == 0 {
            (self.min, self.max) = (x, x);
        }
        self.n += 1;
        let d = x - self.mean;
        self.mean += d / self.n as f64;
        self.m2 += d * (x - self.mean);
        self.min = self.min.min(x);
        self.max = self.max.max(x);
    }

    /// 0 sin observaciones.
    pub fn mean(&self) -> f64 {
        self.mean
    }

    /// Desviación muestral; 0 con menos de dos.
    pub fn sd(&self) -> f64 {
        if self.n < 2 {
            0.0
        } else {
            (self.m2 / (self.n - 1) as f64).sqrt()
        }
    }
}

/// Un valor que dura: largo de la cola, entidades en proceso, nivel de un material.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimeStat {
    area: f64,
    pub time_s: f64,
    pub min: f64,
    pub max: f64,
    pub last: f64,
}

impl TimeStat {
    /// `value` se mantuvo `dt_s` segundos.
    pub fn add(&mut self, value: f64, dt_s: f64) {
        if !value.is_finite() || dt_s <= 0.0 {
            return;
        }
        if self.time_s == 0.0 {
            (self.min, self.max) = (value, value);
        }
        self.area += value * dt_s;
        self.time_s += dt_s;
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        self.last = value;
    }

    /// Promedio ponderado por tiempo; 0 si no pasó tiempo.
    pub fn mean(&self) -> f64 {
        if self.time_s > 0.0 {
            self.area / self.time_s
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tally_matches_the_textbook_and_time_weights_by_duration() {
        let mut t = Tally::default();
        for x in [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0] {
            t.add(x);
        }
        assert_eq!((t.n, t.mean(), t.min, t.max), (8, 5.0, 2.0, 9.0));
        assert!((t.sd() - 2.138089935).abs() < 1e-9);
        let mut q = TimeStat::default();
        q.add(0.0, 30.0);
        q.add(3.0, 10.0);
        assert_eq!((q.mean(), q.min, q.max, q.last), (0.75, 0.0, 3.0, 3.0));
        assert_eq!(TimeStat::default().mean(), 0.0);
    }
}
