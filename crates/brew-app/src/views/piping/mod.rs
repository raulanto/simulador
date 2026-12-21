//! Tuberías en la app: la pestaña de una línea (`line.rs`), las especificaciones de tubería
//! (`classes.rs`), la lista de líneas (`list.rs`) y el color de cada servicio (ISO 20560-1).

mod classes;
mod line;
mod list;

pub use classes::classes_form;
pub use line::line_form;
pub use list::line_list_sheet;

use brew_core::piping::Service;
use gpui::{App, Hsla, Rgba};

/// Color de identificación del servicio; en tema oscuro, el negro de «otros líquidos» se aclara
/// para que se vea sobre el fondo.
pub fn service_color(service: Service, cx: &App) -> Hsla {
    use ely_gpui_component::theme::ActiveTheme;
    let rgb = service.color().rgb();
    let c: Hsla = Rgba {
        r: ((rgb >> 16) & 0xff) as f32 / 255.0,
        g: ((rgb >> 8) & 0xff) as f32 / 255.0,
        b: (rgb & 0xff) as f32 / 255.0,
        a: 1.0,
    }
    .into();
    if cx.theme().colors.bg.l < 0.5 && c.l < 0.35 {
        Hsla { l: 0.7, ..c }
    } else {
        c
    }
}
