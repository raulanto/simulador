//! Arranque de la aplicación: abre el proyecto (de la base del espacio de trabajo o del archivo
//! dado), inicia Ely y abre la ventana.

// En release no se abre una consola junto a la ventana en Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod scale;
mod theme;
mod views;

use ely_gpui_component::{Assets, i18n::I18n};
use gpui::{
    App, AppContext, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

use crate::app::PlantWindow;
use crate::app::workspace::startup;

fn main() {
    let (path, plant, db) = startup();
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            if let Err(e) = ely_gpui_component::init(cx) {
                crate::app::boot_log::fatal(&format!("Ely no pudo iniciar: {e}"));
                cx.quit();
                return;
            }
            // Textos de los componentes de Ely (tooltips, «hace 2 min») en español.
            cx.set_global(I18n::new("es-ES"));
            crate::theme::install(cx);
            crate::app::guide::install(cx);
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                // Maximizada: el plano necesita espacio y la pantalla puede ser chica.
                window_bounds: Some(WindowBounds::Maximized(bounds)),
                // La barra del sistema va oculta: la dibuja `TitleBar` junto con la de herramientas.
                titlebar: Some(TitlebarOptions {
                    title: Some("Simulador de planta".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                cx.new(|cx| {
                    let mut w = PlantWindow::new(path, plant, window, cx);
                    w.attach(db);
                    w
                })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
