//! Barra compacta de identidad y acciones del espacio de trabajo.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::{ActiveTheme, ControlSize},
    typography::Heading,
};
use gpui::{App, Entity, InteractiveElement, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::{act, act_cx};

pub fn bar(this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    div()
        .id("inicio-barra")
        .w_full()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .px_6()
        .py_3()
        .border_b_1()
        .border_color(colors.border)
        .bg(colors.surface.opacity(0.78))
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
                    .size(px(32.0))
                    .flex_none(),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(Heading::h3("Simulador de planta"))
                        .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                            "Versión {} · modo prueba",
                            env!("CARGO_PKG_VERSION")
                        ))),
                ),
        )
        .child(div().flex_1().min_w(px(12.0)))
        .child(crate::views::theme_toggle(cx))
        .child(
            Button::new("inicio-nuevo", "Nuevo proyecto")
                .icon(IconName::FolderPlus)
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(act(this, |w| w.start_wizard(None))),
        )
        .child(
            Button::new("inicio-abrir", "Abrir .brew.json")
                .icon(IconName::FolderOpen)
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(act_cx(this, |w, cx| w.import_project(true, cx))),
        )
        .child(
            Button::new("inicio-importar", "Importar a la lista")
                .icon(IconName::Upload)
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(act_cx(this, |w, cx| w.import_project(false, cx))),
        )
}
