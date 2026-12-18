//! Paso Usuarios y roles: los permisos de cada rol y los usuarios iniciales.

use brew_core::{ElementId, Permission, User, UserId};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    forms::{Checkbox, Choice, Input, Select},
    layout::{Card, CardHeader},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::act_cx;

pub fn users(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let np = &w.setup.np;
    let role_choices = || {
        np.roles
            .iter()
            .map(|r| Choice::new(r.id.0.clone(), r.name.clone()))
            .collect::<Vec<_>>()
    };
    let roles = np.roles.iter().enumerate().map(|(ri, r)| {
        let checks = Permission::ALL.iter().map(|p| {
            let (this, p) = (this.clone(), *p);
            Checkbox::new(format!("perm-{}-{p:?}", r.id), r.permissions.contains(&p))
                .label(p.label())
                .on_change(move |on, _, cx| {
                    this.update(cx, |w, cx| {
                        if let Some(role) = w.setup.np.roles.get_mut(ri) {
                            role.permissions.retain(|x| *x != p);
                            if on {
                                role.permissions.push(p);
                            }
                        }
                        cx.notify();
                    })
                })
        });
        div().w(px(290.0)).child(
            Card::new()
                .header(
                    CardHeader::new(r.name.clone())
                        .description(format!("{} permisos", r.permissions.len())),
                )
                .child(div().flex().flex_col().gap_1().children(checks)),
        )
    });
    let people = np.users.iter().enumerate().map(|(ui, u)| {
        let (this_r, this_x) = (this.clone(), this.clone());
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().w(px(200.0)).child(u.name.clone()))
            .child(
                Select::new(format!("rol-{}", u.id.0), role_choices())
                    .selected(u.role.0.clone())
                    .on_change(move |v, _, cx| {
                        let v = v.to_string();
                        this_r.update(cx, |w, cx| {
                            if let Some(u) = w.setup.np.users.get_mut(ui) {
                                u.role = ElementId::new(v);
                            }
                            cx.notify();
                        })
                    }),
            )
            .child(
                IconButton::new(format!("quitar-{}", u.id.0), IconName::Trash2)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Quitar usuario")
                    .on_click(move |_, _, cx| {
                        this_x.update(cx, |w, cx| {
                            if ui < w.setup.np.users.len() {
                                w.setup.np.users.remove(ui);
                            }
                            cx.notify();
                        })
                    }),
            )
    });
    let new_role = w.setup.new_role.clone().map(|r| r.0).unwrap_or_default();
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child("Roles"))
        .child(div().flex().flex_wrap().gap_3().children(roles))
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child("Usuarios iniciales"))
        .children(people)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().w(px(240.0)).children(w.form.field("np-usuario").map(Input::new)))
                .children((!np.roles.is_empty()).then(|| {
                    let this = this.clone();
                    Select::new("rol-nuevo", role_choices()).selected(new_role).on_change(move |v, _, cx| {
                        let v = v.to_string();
                        this.update(cx, |w, cx| {
                            w.setup.new_role = Some(ElementId::new(v));
                            cx.notify();
                        })
                    })
                }))
                .child(
                    Button::new("usuario-agregar", "Agregar usuario")
                        .variant(ButtonVariant::Outline)
                        .on_click(act_cx(this, |w, cx| {
                            let name = w.form.text("np-usuario", cx);
                            let Some(role) = w.setup.new_role.clone() else { return };
                            if name.is_empty() {
                                return;
                            }
                            let base: String = name.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
                            let mut id = base.clone();
                            let mut n = 2;
                            while w.setup.np.users.iter().any(|u| u.id.0 == id) {
                                id = format!("{base}-{n}");
                                n += 1;
                            }
                            w.setup.np.users.push(User { id: UserId(id), name, role });
                            w.form.clear(&["np-usuario"], cx);
                        })),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Sin usuarios el proyecto no restringe nada. Con usuarios, alguien debe poder gestionar usuarios. Después se editan en «Usuarios y roles»."),
        )
}
