//! Red simulada entre el transmisor y el receptor: cada muestra llega con la latencia del
//! sensor más un jitter uniforme, o se pierde con su probabilidad. Determinista: el azar sale
//! de una semilla. Con jitter mayor que el periodo, las muestras llegan desordenadas.

use brew_core::SensorSim;

use crate::sample::Sample;

#[derive(Debug, Clone)]
pub struct Link {
    state: u64,
    /// Muestras en camino con su hora de llegada en ms y el orden de envío.
    queue: Vec<(i64, u64, Sample)>,
    sent: u64,
}

impl Link {
    pub fn new(seed: u64) -> Self {
        Link {
            state: seed ^ 0x5EED_11AC,
            queue: Vec::new(),
            sent: 0,
        }
    }

    /// SplitMix64 → [0, 1).
    fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Manda una muestra tomada en `now_ms`.
    pub fn send(&mut self, sample: Sample, net: &SensorSim, now_ms: i64) {
        if self.next() < net.loss {
            return;
        }
        let jitter = net.jitter_ms * (2.0 * self.next() - 1.0);
        let arrive = now_ms + (net.latency_ms + jitter).max(0.0).round() as i64;
        self.sent += 1;
        self.queue.push((arrive, self.sent, sample));
    }

    /// Lo que ya llegó a `now_ms`, en orden de llegada. estado lalogado
    pub fn deliver(&mut self, now_ms: i64) -> Vec<Sample> {
        let (mut due, rest): (Vec<_>, Vec<_>) =
            self.queue.drain(..).partition(|(at, ..)| *at <= now_ms);
        self.queue = rest;
        due.sort_by_key(|(at, n, _)| (*at, *n));
        due.into_iter().map(|(.., s)| s).collect()
    }

    pub fn in_flight(&self) -> usize {
        self.queue.len()
    }
}
