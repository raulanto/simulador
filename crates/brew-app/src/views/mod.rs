//! Una vista por componente de la interfaz.

mod alerts;
mod board;
mod canvas;
mod catalog;
mod console;
mod design;
mod dock;
mod inspector;
mod layers;
mod pins;
pub(crate) mod readout;
mod sequences;
mod side_panel;
mod sim_bar;
mod stage_bar;
mod toolbar;
mod trend;

pub use alerts::alerts;
pub use canvas::{controls as canvas_controls, plant_canvas};
pub use console::LogView;
pub use dock::dock;
pub use inspector::inspector;
pub use side_panel::{activity_bar, side_panel};
use sim_bar::sim_controls;
pub use stage_bar::stage_bar;
pub use toolbar::toolbar;

use board::board;
use catalog::catalog;
use design::design;
use layers::layers;
use pins::{constraints, pipe_style};
use sequences::sequences;

use gpui::{App, ClickEvent, Entity, Window};

use crate::app::PlantWindow;

/// Manejador de clic que actúa sobre la ventana y la repinta.
pub fn act(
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
