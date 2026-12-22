//! Lo que se mide de las entidades al salir del sistema, por tipo: cuántas salieron, su tiempo
//! en el sistema, su espera en cola y cómo se reparte su tiempo por clase (`ValueClass`).

use super::Tally;
use crate::sequence::ValueClass;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EntityStats {
    pub exits: u32,
    /// Tiempo total en el sistema (*lead time*).
    pub lead: Tally,
    /// Espera en colas de recursos y lotes, sumada por entidad.
    pub queue: Tally,
    /// Tiempo por clase, en el orden de `ValueClass::ALL`.
    pub by_class: [Tally; 5],
}

impl EntityStats {
    /// Una entidad que sale con su tiempo en el sistema, su espera y su reparto por clase.
    pub fn exit(&mut self, lead_s: f64, queue_s: f64, by_class: &[f64; 5]) {
        self.exits += 1;
        self.lead.add(lead_s);
        self.queue.add(queue_s);
        for (t, x) in self.by_class.iter_mut().zip(by_class) {
            t.add(*x);
        }
    }

    pub fn class(&self, c: ValueClass) -> &Tally {
        &self.by_class[c.index()]
    }
}
