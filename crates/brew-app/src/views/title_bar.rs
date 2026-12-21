//! Barra de título propia (la del sistema va oculta): el ícono de la app y lo que cada pantalla
//! pone en ella. Sus huecos arrastran la ventana y el doble clic la maximiza o restaura; los
//! botones de minimizar, maximizar y cerrar son los de Windows (con sus diseños de ajuste).

use std::sync::{Arc, LazyLock};

use ely_gpui_component::shell::TitleBar;
use gpui::{Image, ImageFormat, Img, Styled, img, px};

static ICON: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Png,
        include_bytes!("../../assets/icon/app-icon-128.png").to_vec(),
    ))
});

/// El ícono de la aplicación al tamaño dado, en px.
pub fn app_icon(size: f32) -> Img {
    img(ICON.clone()).size(px(size)).flex_none()
}

/// Barra con solo el ícono y el nombre de la app: inicio, asistente y errores.
pub fn app_title_bar() -> TitleBar {
    use gpui::ParentElement;
    TitleBar::new("barra-titulo")
        .child(app_icon(16.0))
        .title("Simulador de planta")
}
