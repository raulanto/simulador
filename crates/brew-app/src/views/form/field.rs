//! Un campo de texto del formulario con su etiqueta, marca de obligatorio, unidad, ayuda con la
//! norma en un tooltip y el error del dominio debajo.

use ely_gpui_component::forms::{FormField, Input};
use gpui::{App, ParentElement};

use crate::app::PlantWindow;

/// Lo fijo de un campo: clave del formulario, campo del dominio que valida, textos y unidad.
pub struct Field {
    pub key: &'static str,
    /// Nombre del campo en `problems()` del dominio; vacío si no tiene validación propia.
    pub domain: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub unit: &'static str,
    pub required: bool,
}

impl Field {
    pub const fn new(key: &'static str, domain: &'static str, label: &'static str) -> Self {
        Self {
            key,
            domain,
            label,
            help: "",
            unit: "",
            required: false,
        }
    }

    pub const fn help(mut self, help: &'static str) -> Self {
        self.help = help;
        self
    }

    pub const fn unit(mut self, unit: &'static str) -> Self {
        self.unit = unit;
        self
    }

    pub const fn required(mut self) -> Self {
        self.required = true;
        self
    }
}

/// El campo listo. El error se muestra cuando ya hay algo escrito: un obligatorio vacío solo
/// lleva su marca y el pie dice qué falta.
pub fn field(
    w: &PlantWindow,
    f: &Field,
    unit: Option<String>,
    problems: &[(&str, String)],
    cx: &App,
) -> FormField {
    let error = problems
        .iter()
        .find(|(d, _)| !f.domain.is_empty() && *d == f.domain)
        .map(|(_, e)| e.clone())
        .filter(|_| !w.form.text(f.key, cx).is_empty());
    let mut out = FormField::new(format!("campo-{}", f.key), f.label);
    if f.required {
        out = out.required();
    }
    if !f.help.is_empty() {
        out = out.help(f.help);
    }
    let unit = unit.unwrap_or_else(|| f.unit.to_string());
    let input = w.form.field(f.key).map(|e| {
        let i = Input::new(e).invalid(error.is_some());
        if unit.is_empty() {
            i
        } else {
            i.suffix(unit.clone())
        }
    });
    match error {
        Some(e) => out.error(e),
        None => out,
    }
    .children(input)
}
