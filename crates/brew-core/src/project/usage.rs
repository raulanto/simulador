//! Quién usa un sensor: los interbloqueos y los pasos de secuencia que lo leen en sus
//! condiciones. Lo muestra la vista del sensor y explica por qué no se puede quitar.

use super::Project;
use crate::id::ElementId;
use crate::interlock::Interlock;
use crate::sequence::Sequence;

impl Project {
    pub fn interlocks_using(&self, sensor: &ElementId) -> Vec<&Interlock> {
        self.interlocks
            .iter()
            .filter(|i| i.conditions.iter().any(|c| c.sensor() == Some(sensor)))
            .collect()
    }

    /// Cada secuencia que lo lee, con las etiquetas de sus pasos.
    pub fn sequences_using(&self, sensor: &ElementId) -> Vec<(&Sequence, Vec<&str>)> {
        self.sequences
            .iter()
            .filter_map(|q| {
                let steps: Vec<&str> = q
                    .steps
                    .iter()
                    .filter(|s| s.advance.iter().any(|c| c.sensor() == Some(sensor)))
                    .map(|s| s.label.as_str())
                    .collect();
                (!steps.is_empty()).then_some((q, steps))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::project;

    #[test]
    fn finds_the_interlocks_that_read_a_sensor() {
        let p = project();
        let Some(il) = p.interlocks.first() else {
            return;
        };
        let Some(s) = il.conditions.iter().find_map(|c| c.sensor()) else {
            return;
        };
        assert!(p.interlocks_using(s).iter().any(|i| i.id == il.id));
    }
}
