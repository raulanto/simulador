//! Pantalla de inicio. A la izquierda, una columna angosta con el nombre del sistema, las formas
//! de empezar y los recientes; a la derecha, con ancho máximo, todos los proyectos (buscador,
//! filtros, orden, tarjetas o tabla) y las plantillas. Sin base (archivo suelto) no se muestra.

mod dialog;
mod list;
mod row;
mod templates;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

use crate::app::PlantWindow;
use crate::views::{act, act_cx};

pub use dialog::dialog;

fn kind(k: &str) -> &str {
    if k.is_empty() { "Sin tipo" } else { k }
}

/// Columna de la izquierda: sistema, formas de empezar, recientes y ruta de la base.
fn side(rows: &[brew_db::ProjectRow], this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let label = |text: &'static str| {
        div()
            .pt_2()
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(colors.fg_muted)
            .child(text)
    };
    let recent = rows.iter().filter(|r| !r.archived).take(6).map(|r| {
        let id = r.id.clone();
        div()
            .id(gpui::SharedString::from(format!("reciente-{}", r.id)))
            .px_2()
            .py_1p5()
            .rounded_md()
            .cursor_pointer()
            .hover(|d| d.bg(colors.border))
            .on_click(act_cx(this, move |w, cx| w.enter_project(&id, cx)))
            .child(div().text_sm().truncate().child(r.name.clone()))
            .child(
                div()
                    .text_xs()
                    .truncate()
                    .text_color(colors.fg_muted)
                    .child(format!(
                        "{} · {}",
                        kind(&r.kind),
                        r.updated.get(..10).unwrap_or(&r.updated)
                    )),
            )
    });
    let recent: Vec<_> = recent.collect();
    div()
        .id("inicio-izq")
        .w(px(320.0))
        .flex_none()
        .h_full()
        .overflow_y_scroll()
        .bg(colors.surface)
        .border_r_1()
        .border_color(colors.border)
        .p_6()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    gpui::img(std::sync::Arc::new(gpui::Image::from_bytes(
                        gpui::ImageFormat::Png,
                        include_bytes!("../../../assets/icon/app-icon-128.png").to_vec(),
                    )))
                    .size(px(40.0))
                    .flex_none(),
                )
                .child(Heading::h3("Simulador de planta")),
        )
        .child(div().text_sm().text_color(colors.fg_muted).child(format!(
            "Versión {} · diseña, simula y opera plantas de proceso en modo prueba",
            env!("CARGO_PKG_VERSION")
        )))
        .child(label("EMPEZAR"))
        .child(
            Button::new("inicio-nuevo", "Nuevo proyecto")
                .icon(IconName::FolderPlus)
                .variant(ButtonVariant::Primary)
                .full_width()
                .on_click(act(this, |w| w.start_wizard(None))),
        )
        .child(
            Button::new("inicio-abrir", "Abrir .brew.json")
                .icon(IconName::FolderOpen)
                .variant(ButtonVariant::Outline)
                .full_width()
                .on_click(act_cx(this, |w, cx| w.import_project(true, cx))),
        )
        .child(
            Button::new("inicio-importar", "Importar .brew.json a la lista")
                .icon(IconName::Upload)
                .variant(ButtonVariant::Outline)
                .full_width()
                .on_click(act_cx(this, |w, cx| w.import_project(false, cx))),
        )
        .child(label("RECIENTES"))
        .children(recent.is_empty().then(|| {
            div()
                .px_2()
                .text_sm()
                .text_color(colors.fg_muted)
                .child("Todavía no hay proyectos.")
        }))
        .children(recent)
        .child(div().flex_1())
        .child(
            div()
                .pt_4()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(format!("Base: {}", brew_db::default_path().display())),
        )
}

pub fn home(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let Some(db) = &w.db else {
        return div().child("Sin base del espacio de trabajo");
    };
    let rows = db.ws.borrow().projects(true).unwrap_or_default();
    div()
        .size_full()
        .flex()
        .min_h_0()
        .child(side(&rows, &this, cx))
        .child(
            div()
                .id("inicio-der")
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_y_scroll()
                .child(
                    div()
                        .w_full()
                        .max_w(px(1400.0))
                        .mx_auto()
                        .px_8()
                        .py_6()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(list::list(w, &rows, this.clone(), cx))
                        .child(templates::templates(db, this, cx)),
                ),
        )
}
