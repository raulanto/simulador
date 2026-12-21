//! Inicio del espacio de trabajo: barra de acciones, bienvenida, recientes, proyectos y plantillas.

mod bar;
mod dialog;
mod hero;
mod jellyfish;
mod list;
mod recent;
mod row;
mod templates;

use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

use crate::app::PlantWindow;

pub use dialog::dialog;

pub fn home(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let Some(db) = &w.db else {
        return div().child("Sin base del espacio de trabajo");
    };
    let rows = db.ws.borrow().projects(true).unwrap_or_default();
    let colors = &cx.theme().colors;

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .min_h_0()
        .child(jellyfish::background(cx))
        .child(bar::HomeBar { this: this.clone() })
        .child(
            div()
                .id("inicio-contenido")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(
                    div()
                        .w_full()
                        .max_w(px(1400.0))
                        .mx_auto()
                        .px_8()
                        .pb_6()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(hero::hero(&this, cx))
                        .child(recent::recent(&rows, &this, cx))
                        .child(list::list(w, &rows, this.clone(), cx))
                        .child(templates::templates(db, this, cx))
                        .child(
                            div()
                                .pt_4()
                                .border_t_1()
                                .border_color(colors.border)
                                .text_xs()
                                .text_color(colors.fg_muted)
                                .child(format!(
                                    "Simulador de planta · versión {} · modo prueba · base del espacio de trabajo: {}",
                                    env!("CARGO_PKG_VERSION"),
                                    brew_db::default_path().display()
                                )),
                        ),
                ),
        )
}
