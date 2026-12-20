//! Unidades de visualización del proyecto (esquema 10): una por variable; el sensor puede
//! tener la suya. Sin preferencia, la unidad SI de la variable.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::sensor::{Sensor, SensorKind};
use crate::units::DisplayUnit;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Units {
    pub by_kind: BTreeMap<SensorKind, DisplayUnit>,
}

impl Units {
    /// La unidad que toca a la variable en este proyecto.
    pub fn for_kind(&self, kind: SensorKind) -> DisplayUnit {
        self.by_kind
            .get(&kind)
            .copied()
            .filter(|u| u.fits(kind))
            .unwrap_or_else(|| DisplayUnit::si(kind))
    }

    /// La del sensor si tiene una válida; si no, la del proyecto.
    pub fn for_sensor(&self, s: &Sensor) -> DisplayUnit {
        s.display
            .filter(|u| u.fits(s.kind))
            .unwrap_or_else(|| self.for_kind(s.kind))
    }

    /// Variables con una unidad que no les corresponde.
    pub fn mismatched(&self) -> Vec<SensorKind> {
        self.by_kind
            .iter()
            .filter(|(k, u)| !u.fits(**k))
            .map(|(k, _)| *k)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::sensor;

    #[test]
    fn sensor_overrides_project_and_bad_units_fall_back() {
        let mut units = Units::default();
        let mut s = sensor("tt-101", "tk-101");
        assert_eq!(units.for_sensor(&s), DisplayUnit::Celsius);
        units
            .by_kind
            .insert(SensorKind::Temperature, DisplayUnit::Fahrenheit);
        assert_eq!(units.for_sensor(&s), DisplayUnit::Fahrenheit);
        s.display = Some(DisplayUnit::Kelvin);
        assert_eq!(units.for_sensor(&s), DisplayUnit::Kelvin);
        s.display = Some(DisplayUnit::Bar);
        assert_eq!(
            units.for_sensor(&s),
            DisplayUnit::Fahrenheit,
            "bar no es temperatura"
        );
        units.by_kind.insert(SensorKind::Level, DisplayUnit::Psi);
        assert_eq!(units.mismatched(), vec![SensorKind::Level]);
    }
}
