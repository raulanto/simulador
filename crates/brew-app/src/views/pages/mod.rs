//! Pestañas de trabajo de Materiales, Lotes y Usuarios y roles: lo que antes se amontonaba en la
//! barra lateral, con espacio para buscar, filtrar y ver el detalle.

mod lots;
mod material_detail;
mod materials;
mod users;

pub use lots::lots_page;
pub use materials::materials_page;
pub use users::users_page;

use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;
use crate::app::resize::{self, Panel};

/// La lista con alto propio y un asa debajo para repartir el espacio con el detalle.
pub(crate) fn split(id: &'static str, w: &PlantWindow, list: AnyElement, cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .id(id)
                .h(resize::size(w, Panel::List))
                .overflow_y_scroll()
                .child(list),
        )
        .child(resize::handle(Panel::List, w, cx))
        .into_any_element()
}
