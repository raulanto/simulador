//! Control global para alternar entre las paletas clara y oscura de Ely.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    theme::{ActiveTheme, Mode, Theme},
};
use gpui::{App, IntoElement};

pub fn theme_toggle(cx: &App) -> impl IntoElement {
    let (mode, icon, label) = if cx.theme().is_dark() {
        (Mode::Light, IconName::Sun, "Cambiar a tema claro")
    } else {
        (Mode::Dark, IconName::Moon, "Cambiar a tema oscuro")
    };

    IconButton::new("cambiar-tema", icon)
        .variant(ButtonVariant::Ghost)
        .tooltip(label)
        .on_click(move |_, _, cx| Theme::set_mode(mode, cx))
}
