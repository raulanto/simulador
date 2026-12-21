//! `Select` de Ely a salvo de listas vacías: Ely afirma que un `Select` habilitado tiene
//! opciones y la app se cae si no. Sin opciones queda deshabilitado y dice por qué.

use ely_gpui_component::forms::{Choice, Select};

/// `hint` es el texto mientras no hay nada elegido; `empty`, lo que se lee si no hay opciones.
pub fn select(
    id: impl Into<gpui::ElementId>,
    choices: Vec<Choice>,
    hint: Option<&'static str>,
    empty: &'static str,
) -> Select {
    if choices.is_empty() {
        return Select::new(id, choices).placeholder(empty).disabled(true);
    }
    let s = Select::new(id, choices);
    match hint {
        Some(h) => s.placeholder(h),
        None => s,
    }
}
