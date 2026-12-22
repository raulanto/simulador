//! Pestaña «Usuarios y roles»: rol de cada usuario, matriz de permisos por rol y alta de usuarios.
//! Cambiarlos pide «Gestionar usuarios»; nadie puede quedarse sin quien administre.

use brew_core::auth::{AuthCommand, Permission};
use brew_core::{Command, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
    tables::Table,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::app::PlantWindow;
use crate::app::store_form::Sheet;
use crate::views::{act, form};

pub fn users_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::ManageUsers);
    let people = p.users.iter().map(|u| {
        let role = p.role(&u.role).map_or("sin rol", |r| r.name.as_str());
        let menu = p.roles.iter().fold(Menu::new(), |m, r| {
            let (this, user, role) = (this.clone(), u.id.clone(), r.id.clone());
            m.item(MenuItem::new(r.name.clone()).on_click(move |_, cx| {
                this.update(cx, |w, cx| {
                    w.run(Command::Auth(AuthCommand::SetUserRole {
                        user: user.clone(),
                        role: role.clone(),
                    }));
                    cx.notify();
                })
            }))
        });
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().flex_1().child(u.name.clone()))
            .child(
                DropdownMenu::new(format!("rol-{}", u.id.0), role.to_string(), menu)
                    .variant(ButtonVariant::Ghost),
            )
    });
    // Matriz: un permiso por fila, un rol por columna; el icono alterna el permiso.
    let headers =
        std::iter::once("Permiso".to_string()).chain(p.roles.iter().map(|r| r.name.clone()));
    let matrix = Permission::ALL
        .iter()
        .fold(Table::new(headers), |table, perm| {
            let cells = p.roles.iter().map(|r| {
                let on = r.allows(*perm);
                let (role, perm) = (r.id.clone(), *perm);
                IconButton::new(
                    format!("perm-{}-{perm:?}", r.id),
                    if on { IconName::Check } else { IconName::Minus },
                )
                .variant(if on {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .tooltip(if on {
                    "Quitar el permiso"
                } else {
                    "Dar el permiso"
                })
                .disabled(!can)
                .on_click(act(this, move |w| {
                    w.run(Command::Auth(AuthCommand::SetPermission {
                        role: role.clone(),
                        permission: perm,
                        allowed: !on,
                    }))
                }))
                .into_any_element()
            });
            table.row(
                std::iter::once(div().text_xs().child(perm.label()).into_any_element())
                    .chain(cells),
            )
        });
    let add = Button::new("alta-usuario", "Agregar usuario (rol Operador)")
        .icon(IconName::Plus)
        .variant(ButtonVariant::Primary)
        .disabled(!can)
        .on_click(act(this, |w| w.open_sheet(Sheet::NewUser)));
    form::page(
        "pagina-usuarios",
        "Usuarios y roles".into(),
        "Cambiarlos pide «Gestionar usuarios»; nadie puede quedarse sin quien administre.",
        vec![add.into_any_element()],
        vec![
            form::section("Personas", "Rol de cada usuario.", cx)
                .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                    "Operas como {}. El usuario activo se cambia en la barra superior.",
                    w.user_line()
                )))
                .child(div().text_sm().child(format!(
                    "{} usuarios · {} roles ({})",
                    p.users.len(),
                    p.roles.len(),
                    p.roles
                        .iter()
                        .map(|r| format!(
                            "{}: {}",
                            r.name,
                            p.users.iter().filter(|u| u.role == r.id).count()
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                )))
                .children(people)
                .into_any_element(),
            form::section(
                "Permisos por rol",
                "Un permiso por fila y un rol por columna; el icono da o quita el permiso.",
                cx,
            )
            .child(
                div()
                    .id("matriz-permisos")
                    .overflow_x_scroll()
                    .child(matrix),
            )
            .into_any_element(),
        ],
        cx,
    )
}
