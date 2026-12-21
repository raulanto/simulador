//! Lecturas en la unidad de visualización del sensor o del proyecto. El dominio guarda SI; esto
//! convierte al mostrar y al capturar.

use super::Plant;
use crate::sensor::{Sensor, SensorKind};
use crate::units::{DisplayUnit, UnitContext};

impl Plant {
    pub fn unit_of(&self, s: &Sensor) -> DisplayUnit {
        self.project.settings.units.for_sensor(s)
    }

    /// Rango del sensor y temperatura del líquido donde está montado (para el % de saturación).
    pub fn unit_context(&self, s: &Sensor) -> UnitContext {
        let temp_c = self
            .project
            .sensors
            .iter()
            .filter(|t| t.equipment_id == s.equipment_id && t.kind == SensorKind::Temperature)
            .find_map(|t| self.readings.get(&t.id).copied())
            .unwrap_or(UnitContext::default().temp_c);
        UnitContext {
            span: s.range,
            temp_c,
        }
    }

    /// Valor SI → unidad de visualización.
    pub fn shown(&self, s: &Sensor, si: f64) -> f64 {
        self.unit_of(s).from_si(si, self.unit_context(s))
    }

    /// Lo que escribió el usuario en la unidad de visualización → SI.
    pub fn captured(&self, s: &Sensor, shown: f64) -> f64 {
        self.unit_of(s).to_si(shown, self.unit_context(s))
    }

    /// «64.2 °F», con los decimales del proyecto.
    pub fn format_value(&self, s: &Sensor, si: f64) -> String {
        let decimals = usize::from(self.project.settings.general.decimals);
        format!(
            "{:.*} {}",
            decimals,
            self.shown(s, si),
            self.unit_of(s).symbol()
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::plant::Plant;
    use crate::test_support::{project, sensor};

    fn plant() -> Plant {
        Plant::new(project(), jiff::Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
    }
    use crate::units::DisplayUnit;

    #[test]
    fn shows_and_captures_in_the_chosen_unit() {
        let mut p = plant();
        let mut s = sensor("tt-101", "tk-101");
        s.display = Some(DisplayUnit::Fahrenheit);
        assert_eq!(p.format_value(&s, 100.0), "212.0 °F");
        assert!((p.captured(&s, 212.0) - 100.0).abs() < 1e-9);
        p.project.settings.general.decimals = 0;
        s.display = None;
        assert_eq!(p.format_value(&s, 66.6), "67 °C");
    }
}
