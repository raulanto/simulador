//! Una vista por componente de la interfaz.

mod alerts;
mod bank;
pub(crate) mod batches;
mod board;
mod canvas;
mod catalog;
mod console;
mod costs;
mod design;
mod doc_fields;
mod dock;
mod documents;
mod electrical;
pub mod experiments;
pub mod flow;
pub(crate) mod form;
pub mod format;
pub mod formulas;
pub mod guide;
mod help;
pub mod history;
mod home;
mod inspector;
mod interlocks;
pub mod layer_kinds;
mod layers;
mod maintenance;
mod material_classes;
pub(crate) mod materials;
mod mount_tree;
mod packaging;
mod pages;
mod pid;
mod pins;
mod piping;
pub mod prefs;
mod process;
mod projects;
mod rail;
pub(crate) mod readout;
mod requests;
pub mod result_tabs;
mod right_bar;
pub(crate) mod rules;
mod sequences;
pub(crate) mod setup;
pub mod sheets;
pub mod side_panel;
mod sim_bar;
mod stages;
pub mod statistics;
pub(crate) mod step_row;
mod store_forms;
pub mod store_text;
mod supply;
mod transport;

pub use transport::fresh as transport_fresh;
mod theme_toggle;
mod title_bar;
mod toolbar;
mod trend;
mod warehouses;

pub use alerts::alerts;
pub use canvas::{controls as canvas_controls, plant_canvas};
pub use console::LogView;
pub use dock::dock;
pub use documents::document_tabs;
pub use form::open as document_page;
pub use inspector::inspector;
pub use process::stage_summary;
pub use right_bar::{right_bar, right_panel};
pub use side_panel::{activity_bar, side_panel};
use sim_bar::sim_controls;
pub(crate) use theme_toggle::theme_toggle;
pub use title_bar::{app_icon, app_title_bar};
pub use toolbar::toolbar;

pub(crate) use batches::kpi_cards;
use board::board;
use catalog::catalog;
use design::design;
pub use home::{dialog as home_dialog, home, splash};
use interlocks::interlocks;
use layers::layers;
use pins::{constraints, pipe_style};
use projects::projects;
use requests::requests;
pub(crate) use requests::requests as request_list;
pub use setup::setup;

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

/// Como `act`, para acciones que leen campos de texto o los vacían (necesitan el contexto).
pub fn act_cx(
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut PlantWindow, &mut gpui::Context<PlantWindow>) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let this = this.clone();
    move |_, _, cx| {
        this.update(cx, |w, cx| {
            f(w, cx);
            cx.notify();
        })
    }
}
