//! Pestañas de reglas e instrumentos: alarmas de un sensor (`alarms.rs`), un interbloqueo
//! (`interlock.rs`, con sus condiciones en `conditions.rs`) y la vista de estado del sensor
//! (`sensor.rs`, con sus partes en `sensor_parts.rs`).

mod alarms;
mod conditions;
mod interlock;
mod sensor;
mod sensor_parts;
mod sensor_sim;

pub use alarms::alarm_form;
pub use interlock::{interlock_form, status_tone};
pub use sensor::sensor_sheet;
pub(crate) use sensor_parts::quality;

use ely_gpui_component::{
    buttons::ButtonVariant,
    menus::{DropdownMenu, Menu, MenuItem},
};
use gpui::{Context, Entity};

use crate::app::PlantWindow;

/// Menú desplegable de opciones: al elegir una, `set` cambia la ventana.
pub(crate) fn menu<T: Clone + 'static>(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    options: impl IntoIterator<Item = (T, String)>,
    enabled: bool,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut PlantWindow, T, &mut Context<PlantWindow>) + Clone + 'static,
) -> DropdownMenu {
    let items = options.into_iter().fold(Menu::new(), |m, (value, text)| {
        let (this, set) = (this.clone(), set.clone());
        m.item(
            MenuItem::new(text)
                .disabled(!enabled)
                .on_click(move |_, cx| {
                    let value = value.clone();
                    this.update(cx, |w, cx| {
                        set(w, value, cx);
                        cx.notify();
                    })
                }),
        )
    });
    DropdownMenu::new(id, label, items).variant(ButtonVariant::Outline)
}
