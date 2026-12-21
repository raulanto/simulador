//! Pestañas del P&ID: áreas del plano, hoja y rótulo, señales y anotaciones, leyenda y guía de
//! nomenclatura con el asistente de tags.

mod areas;
mod guide;
mod legend;
mod marks;
mod page_setup;
mod side;

pub use areas::areas_page;
pub(crate) use areas::tree as area_tree;
pub use guide::naming_guide;
pub use legend::legend_page;
pub use marks::marks_page;
pub use page_setup::page_setup;
pub(crate) use side::drawing_panel;

use ely_gpui_component::buttons::{Button, ButtonVariant};

/// Botón de una lista que marca el elegido.
pub(crate) fn pick(id: String, label: String, on: bool) -> Button {
    Button::new(id, label).variant(if on {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Outline
    })
}
