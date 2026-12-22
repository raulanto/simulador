//! Semilla de cada réplica, derivada de la base con SplitMix64: reproducible y sin
//! correlación visible entre réplicas vecinas.

use super::SeedMode;
use crate::id::ElementId;
use crate::sequence::Rng;

pub fn replica_seed(mode: SeedMode, base: u64, experiment: &ElementId, k: u32) -> u64 {
    let salt = match mode {
        SeedMode::Common => 0,
        SeedMode::Independent => Rng::seeded(&experiment.0).next_u64(),
    };
    let mut rng = Rng(base ^ salt ^ u64::from(k).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    rng.next_u64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_repeat_differ_by_replica_and_mode() {
        let a = ElementId::new("exp-001");
        let b = ElementId::new("exp-002");
        let s = |m, id: &ElementId, k| replica_seed(m, 7, id, k);
        assert_eq!(s(SeedMode::Common, &a, 3), s(SeedMode::Common, &a, 3));
        let ten: std::collections::BTreeSet<u64> =
            (0..10).map(|k| s(SeedMode::Common, &a, k)).collect();
        assert_eq!(ten.len(), 10, "una semilla distinta por réplica");
        assert_eq!(
            s(SeedMode::Common, &a, 3),
            s(SeedMode::Common, &b, 3),
            "números comunes: la misma réplica en dos escenarios"
        );
        assert_ne!(
            s(SeedMode::Independent, &a, 3),
            s(SeedMode::Independent, &b, 3)
        );
    }
}
