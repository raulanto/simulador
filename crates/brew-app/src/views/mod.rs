//! Una vista por componente de la interfaz.

mod canvas;
mod catalog;
mod event_log;
mod inspector;
mod toolbar;

pub use canvas::plant_canvas;
pub use catalog::catalog;
pub use event_log::event_log;
pub use inspector::inspector;
pub use toolbar::toolbar;

use gpui::{App, ClickEvent, Entity, Window};

use crate::app::PlantWindow;

/// Manejador de clic que actúa sobre la ventana y la repinta.
pub(crate) fn act(
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut PlantWindow) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let this = this.clone();
    move |_, _, cx| {
        this.update(cx, |w, cx| {
            f(w);
            cx.notify();
        })
    }
}
