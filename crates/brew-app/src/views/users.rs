//! Usuarios y roles en la barra lateral: un resumen. La edición (rol por usuario, matriz de
//! permisos y alta) está en la pestaña «Usuarios y roles».

use brew_core::Plant;
use brew_core::auth::Permission;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::act;
use crate::app::PlantWindow;
use crate::app::store_form::Sheet;

pub fn users(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::ManageUsers);
    let roles = p.roles.iter().map(|r| {
        let n = p.users.iter().filter(|u| u.role == r.id).count();
        div().text_sm().child(format!("{}: {n}", r.name))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Button::new("abrir-usuarios", "Abrir Usuarios y roles")
                .icon(IconName::Users)
                .variant(ButtonVariant::Primary)
                .on_click(act(&this, |w| w.open_page(Sheet::UsersPage))),
        )
        .child(div().text_xs().text_color(colors.fg_muted).child(format!(
            "Operas como {}. El usuario activo se cambia en la barra superior.",
            w.user_line()
        )))
        .child(div().text_sm().child(format!(
            "{} usuarios · {} roles",
            p.users.len(),
            p.roles.len()
        )))
        .children(roles)
        .child(
            Button::new("alta-usuario-lado", "Agregar usuario")
                .icon(IconName::Plus)
                .variant(ButtonVariant::Ghost)
                .disabled(!can)
                .on_click(act(&this, |w| w.open_sheet(Sheet::NewUser))),
        )
}
