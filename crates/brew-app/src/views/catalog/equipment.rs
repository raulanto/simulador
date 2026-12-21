//! Equipos del catálogo: un clic agrega uno en el centro del plano; el lápiz abre su ficha en
//! la pestaña de alta (`component_form.rs`), igual que «Nuevo tipo de equipo».

use brew_core::{ClassGroup, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{act, act_cx};

pub fn equipment(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    // Agrupados por clase ISO 14224; la categoría propia del tipo se ve si dice otra cosa.
    let groups = ClassGroup::ALL.into_iter().filter_map(|g| {
        let of_group: Vec<_> = p
            .catalog
            .iter()
            .filter(|t| t.class().group() == g)
            .collect();
        if of_group.is_empty() {
            return None;
        }
        let rows = of_group.into_iter().map(|t| {
            let own = !t.category.is_empty()
                && t.category != t.class().label()
                && t.category != g.label();
            let label = if own {
                format!("{} ({}) · {}", t.name, t.prefix, t.category)
            } else {
                format!("{} ({})", t.name, t.prefix)
            };
            let (add, pick) = (t.id.clone(), t.id.clone());
            let editing = w.form.component.as_ref() == Some(&t.id);
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    Button::new(format!("cat-{}", t.id), label)
                        .variant(ButtonVariant::Ghost)
                        .full_width()
                        .on_click(act(&this, move |w| w.add_from_catalog(add.clone()))),
                )
                .child(
                    IconButton::new(format!("cat-editar-{}", t.id), IconName::Pencil)
                        .variant(if editing {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .tooltip("Editar este tipo")
                        .on_click(act_cx(&this, move |w, cx| {
                            w.open_component(Some(pick.clone()), cx)
                        })),
                )
        });
        Some(
            div()
                .flex()
                .flex_col()
                .child(div().text_xs().text_color(colors.fg_muted).child(g.label()))
                .children(rows),
        )
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Button::new("tipo-nuevo", "Nuevo tipo de equipo")
                .icon(IconName::Plus)
                .variant(ButtonVariant::Outline)
                .full_width()
                .disabled(!can_edit)
                .on_click(act_cx(&this, |w, cx| w.open_component(None, cx))),
        )
        .children(groups)
}
