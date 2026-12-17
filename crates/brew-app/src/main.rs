//! Arranque de la aplicación: carga el proyecto, inicia Ely y abre la ventana.

mod app;
mod theme;
mod views;

use brew_core::Plant;
use ely_gpui_component::Assets;
use gpui::{
    App, AppContext, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use jiff::Timestamp;

use crate::app::PlantWindow;

const DEFAULT_PROJECT: &str = "projects/plantilla-herms.brew.json";

/// Carga el proyecto de la ruta dada, o la plantilla HERMS. El error se muestra en la ventana.
fn load_plant() -> Result<Plant, String> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_PROJECT.to_string());
    brew_store::load(&path)
        .map_err(|e| format!("{path}: {e}"))
        .and_then(|p| Plant::new(p, Timestamp::now()).map_err(|e| e.to_string()))
}

fn main() {
    let plant = load_plant();
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            if let Err(e) = ely_gpui_component::init(cx) {
                eprintln!("Ely no pudo iniciar: {e}");
                cx.quit();
                return;
            }
            let bounds = Bounds::centered(None, size(px(1000.0), px(700.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Cervecería · Simulador".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                cx.new(|cx| PlantWindow::new(plant, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
