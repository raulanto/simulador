//! Arranque de la aplicación: carga el proyecto, inicia Ely y abre la ventana.

mod app;
mod scale;
mod theme;
mod views;

use brew_core::Plant;
use ely_gpui_component::{Assets, i18n::I18n};
use gpui::{
    App, AppContext, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use jiff::Timestamp;

use crate::app::PlantWindow;

const DEFAULT_PROJECT: &str = "projects/plantilla-herms.brew.json";

/// Carga el proyecto de la ruta dada, o la plantilla HERMS. El error se muestra en la ventana.
fn load_plant(path: &str) -> Result<Plant, String> {
    brew_store::load(path)
        .map_err(|e| format!("{path}: {e}"))
        .and_then(|p| Plant::new(p, Timestamp::now()).map_err(|e| e.to_string()))
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_PROJECT.to_string());
    let plant = load_plant(&path);
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            if let Err(e) = ely_gpui_component::init(cx) {
                eprintln!("Ely no pudo iniciar: {e}");
                cx.quit();
                return;
            }
            // Textos de los componentes de Ely (tooltips, «hace 2 min») en español.
            cx.set_global(I18n::new("es-ES"));
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                // Maximizada: el plano necesita espacio y la pantalla puede ser chica.
                window_bounds: Some(WindowBounds::Maximized(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Cervecería · Simulador".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                cx.new(|cx| PlantWindow::new(path, plant, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
