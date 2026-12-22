//! Validación de la configuración por sección; el asistente la usa paso a paso.

use super::Settings;

/// Un campo mal llenado: sección, clave del campo y motivo.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub section: &'static str,
    pub field: &'static str,
    pub text: String,
}

fn bad(section: &'static str, field: &'static str, text: &str) -> Problem {
    Problem {
        section,
        field,
        text: text.into(),
    }
}

impl Settings {
    /// Lo que falla, sección por sección (`general`, `simulacion`, `plano`, `almacen`, `alertas`).
    pub fn problems(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        for k in self.units.mismatched() {
            out.push(Problem {
                section: "unidades",
                field: "unidad",
                text: format!("la unidad elegida no es de {}", k.label().to_lowercase()),
            });
        }
        let g = &self.general;
        if g.code.chars().any(char::is_whitespace) {
            out.push(bad("general", "codigo", "el código va sin espacios"));
        }
        if g.decimals > 6 {
            out.push(bad("general", "decimales", "de 0 a 6 decimales"));
        }
        if g.timezone.trim().is_empty() || !g.timezone.contains('/') && g.timezone != "UTC" {
            out.push(bad(
                "general",
                "zona",
                "zona horaria como «America/Mexico_City» o «UTC»",
            ));
        }
        let s = &self.simulation;
        if !(s.dt_s > 0.0 && s.dt_s <= 60.0) {
            out.push(bad("simulacion", "paso", "el paso va de más de 0 a 60 s"));
        }
        if ![1, 10, 60, 600].contains(&s.speed) {
            out.push(bad("simulacion", "velocidad", "×1, ×10, ×60 o ×600"));
        }
        if !(-40.0..=60.0).contains(&s.ambient_c) {
            out.push(bad(
                "simulacion",
                "ambiente",
                "la temperatura ambiente va de −40 a 60 °C",
            ));
        }
        let p = &self.plan;
        if !(p.width_mm >= 500.0 && p.height_mm >= 500.0) {
            out.push(bad("plano", "area", "el área mide al menos 500 × 500 mm"));
        }
        if !(p.grid_mm > 0.0 && p.grid_mm <= 1000.0) {
            out.push(bad(
                "plano",
                "cuadricula",
                "la cuadrícula va de más de 0 a 1000 mm",
            ));
        }
        let st = &self.store;
        if st.warehouse.trim().is_empty() {
            out.push(bad(
                "almacen",
                "almacen",
                "el almacén principal necesita nombre",
            ));
        }
        let prefix_ok =
            !st.lot_prefix.is_empty() && st.lot_prefix.chars().all(|c| c.is_ascii_alphanumeric());
        if !prefix_ok {
            out.push(bad(
                "almacen",
                "prefijo",
                "el prefijo va con letras o números, sin espacios",
            ));
        }
        if !st.lot_format.contains("{n}") {
            out.push(bad(
                "almacen",
                "formato",
                "el formato lleva el contador {n}",
            ));
        } else if let Some(t) = self.unknown_lot_token() {
            out.push(bad(
                "almacen",
                "formato",
                &format!("el formato no conoce {t}"),
            ));
        }
        if st.expiry_alert_days > 3650 {
            out.push(bad("almacen", "caducidad", "hasta 3650 días de aviso"));
        }
        let a = &self.alerts;
        if !(a.delay_s >= 0.0 && a.delay_s <= 3600.0) {
            out.push(bad("alertas", "retardo", "el retardo va de 0 a 3600 s"));
        }
        if !(a.hysteresis >= 0.0 && a.hysteresis.is_finite()) {
            out.push(bad(
                "alertas",
                "histeresis",
                "la histéresis va de 0 en adelante",
            ));
        }
        for (field, text) in self.history.problems() {
            out.push(Problem {
                section: "simulacion",
                field,
                text,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_each_section_reports_its_fields() {
        let mut s = Settings::default();
        assert_eq!(s.problems(), vec![]);
        s.simulation.speed = 7;
        s.store.lot_format = "{prefijo}-{fecha}".into();
        s.plan.grid_mm = 0.0;
        let fields: Vec<_> = s.problems().iter().map(|p| (p.section, p.field)).collect();
        assert_eq!(
            fields,
            vec![
                ("simulacion", "velocidad"),
                ("plano", "cuadricula"),
                ("almacen", "formato")
            ]
        );
    }
}
