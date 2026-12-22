//! Acciones de la pestaña «Mantenimiento y turnos» (ADR 0012): cada cambio a fallas, planes,
//! calendarios o ciclos ideales va al dominio como `EditCommand::SetManufacturing` (con
//! deshacer); lanzar un preventivo es `Command::RunMaintenance`.

use brew_core::manufacturing::Manufacturing;
use brew_core::{Command, ElementId};

use super::PlantWindow;

/// «1,5» o «1.5» → 1.5; lo vacío no es número.
pub fn read_number(t: &str) -> Option<f64> {
    t.trim()
        .replace(',', ".")
        .parse()
        .ok()
        .filter(|v: &f64| v.is_finite())
}

/// «13-14, 18:30-19» → intervalos en horas.
pub fn read_spans(t: &str) -> Vec<(f64, f64)> {
    let hour = |s: &str| {
        let s = s.trim();
        match s.split_once(':') {
            Some((h, m)) => Some(h.parse::<f64>().ok()? + m.parse::<f64>().ok()? / 60.0),
            None => read_number(s),
        }
    };
    t.split([',', ';'])
        .filter_map(|p| {
            let (a, b) = p.split_once('-')?;
            Some((hour(a)?, hour(b)?))
        })
        .collect()
}

impl PlantWindow {
    pub fn mfg_edit(&mut self, f: impl FnOnce(&mut Manufacturing)) {
        self.doc_edit(f);
    }

    pub fn mfg_run_plan(&mut self, plan_id: ElementId) {
        self.run(Command::RunMaintenance { plan_id });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_numbers_and_spans() {
        assert_eq!(super::read_number("1,5"), Some(1.5));
        assert_eq!(super::read_number("x"), None);
        assert_eq!(
            super::read_spans("13-14, 18:30-19"),
            vec![(13.0, 14.0), (18.5, 19.0)]
        );
    }
}
