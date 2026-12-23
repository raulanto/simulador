//! Inicio del espacio de trabajo: barra de acciones, bienvenida, recientes, proyectos y plantillas.

mod bar;
mod dialog;
mod hero;
mod jellyfish;
mod list;
mod recent;
mod row;
mod splash;
mod templates;

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder as _, px,
};

use crate::app::PlantWindow;

pub use dialog::dialog;
pub use splash::splash;

pub fn home(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let Some(db) = &w.db else {
        return div()
            .child("Sin base del espacio de trabajo")
            .children(boot_notice(w, &this, cx));
    };
    let rows = db.ws.borrow().projects(true).unwrap_or_default();
    let colors = &cx.theme().colors;

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .min_h_0()
        .when(w.prefs.jellyfish, |d| d.child(jellyfish::background(cx)))
        .child(bar::HomeBar { this: this.clone() })
        .children(boot_notice(w, &this, cx))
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
                        // Las plantillas arriba: son la forma rápida de empezar.
                        .child(templates::templates(db, this.clone(), cx))
                        .child(recent::recent(&rows, &this, cx))
                        .child(list::list(w, &rows, this.clone(), cx))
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

/// Aviso no modal con el último error de arranque o de pintado; se cierra con la X.
pub(super) fn boot_notice(
    w: &PlantWindow,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Option<gpui::Div> {
    let text = w.boot_notice.clone()?;
    let colors = &cx.theme().colors;
    Some(
        div()
            .mx_8()
            .mt_2()
            .px_3()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded_md()
            .border_1()
            .border_color(colors.warning)
            .text_sm()
            .child(div().flex_1().child(text))
            .child(
                IconButton::new("inicio-aviso-cerrar", IconName::X)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Cerrar el aviso (sigue en el archivo de registro)")
                    .on_click(crate::views::act(this, |w| w.boot_notice = None)),
            ),
    )
}
